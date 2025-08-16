use anyhow::Result;
use chrono::{Utc, Duration};
use r2d2::Pool;
use r2d2_sqlite::SqliteConnectionManager;
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use jsonwebtoken::{encode, decode, Header, Validation, EncodingKey, DecodingKey, Algorithm};
use bcrypt::{hash, verify, DEFAULT_COST};
use directories::ProjectDirs;
use sha2::{Sha256, Digest};
use keyring::Entry;
use crate::utils::{encrypt, decrypt, random_bytes};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    sub: String,
    exp: usize,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct User {
    pub id: i64,
    pub email_hash: String,
    pub email_enc: String,
    pub password_hash: String,
    pub created_at: i64,
}

#[derive(Clone)]
pub struct AuthState {
    pub pool: Pool<SqliteConnectionManager>,
    jwt_secret: Vec<u8>,
    enc_secret: Vec<u8>,
}

impl AuthState {
    pub fn init() -> Result<Self> {
        let proj = ProjectDirs::from("dev", "OpenHands", "PdfEditor").unwrap();
        let data_dir = proj.data_dir();
        std::fs::create_dir_all(data_dir)?;
        let db_path = data_dir.join("app.db");
        let manager = SqliteConnectionManager::file(&db_path);
        let pool = Pool::new(manager)?;
        {
            let conn = pool.get()?;
            conn.execute_batch(
                "CREATE TABLE IF NOT EXISTS users (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    email_hash TEXT UNIQUE NOT NULL,
                    email_enc TEXT NOT NULL,
                    password_hash TEXT NOT NULL,
                    created_at INTEGER NOT NULL
                );
                CREATE TABLE IF NOT EXISTS subscriptions (
                    user_id INTEGER PRIMARY KEY,
                    status TEXT NOT NULL,
                    updated_at INTEGER NOT NULL,
                    FOREIGN KEY(user_id) REFERENCES users(id)
                );
                CREATE TABLE IF NOT EXISTS kv (
                    k TEXT PRIMARY KEY,
                    v TEXT NOT NULL
                );"
            )?;
        }
        // Store JWT secret in system keyring if available, fallback to SQLite kv
        let entry = Entry::new("pdf-editor", "jwt_secret");
        let jwt_secret = match entry.get_password() {
            Ok(s) => base64::decode(s).unwrap_or_else(|_| random_bytes(32)),
            Err(_) => {
                let sec = random_bytes(32);
                let _ = entry.set_password(&base64::encode(&sec));
                let _ = Self::kv_set(&pool, "jwt_secret", &base64::encode(&sec));
                sec
            }
        };
        // Separate encryption secret for PII
        let enc_entry = Entry::new("pdf-editor", "enc_secret");
        let enc_secret = match enc_entry.get_password() {
            Ok(s) => base64::decode(s).unwrap_or_else(|_| random_bytes(32)),
            Err(_) => {
                // Try kv fallback first (migration from previous sessions)
                if let Some(v) = Self::kv_get(&pool, "enc_secret")? {
                    base64::decode(v).unwrap_or_else(|_| random_bytes(32))
                } else {
                    let sec = random_bytes(32);
                    let _ = enc_entry.set_password(&base64::encode(&sec));
                    let _ = Self::kv_set(&pool, "enc_secret", &base64::encode(&sec));
                    sec
                }
            }
        };
        Ok(Self { pool, jwt_secret, enc_secret })
    }

    fn kv_get(pool: &Pool<SqliteConnectionManager>, k: &str) -> Result<Option<String>> {
        let conn = pool.get()?;
        Ok(conn.query_row("SELECT v FROM kv WHERE k=?1", params![k], |r| r.get::<_, String>(0)).optional()?)
    }

    fn kv_set(pool: &Pool<SqliteConnectionManager>, k: &str, v: &str) -> Result<()> {
        let conn = pool.get()?;
        conn.execute(
            "INSERT INTO kv(k,v) VALUES(?1,?2)
             ON CONFLICT(k) DO UPDATE SET v=excluded.v",
            params![k, v],
        )?;
        Ok(())
    }

    pub fn register(&self, email: String, password: String) -> Result<i64> {
        let ph = hash(password, DEFAULT_COST)?;
        let now = Utc::now().timestamp();
        let conn = self.pool.get()?;
        let mut hasher = Sha256::new();
        hasher.update(email.as_bytes());
        let email_hash = hex::encode(hasher.finalize());
        let email_enc = crate::utils::encrypt(&self.enc_secret, email.as_bytes())?;
        conn.execute(
            "INSERT INTO users(email_hash, email_enc, password_hash, created_at) VALUES(?1,?2,?3,?4)",
            params![email_hash, email_enc, ph, now],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn login(&self, email: String, password: String) -> Result<String> {
        let conn = self.pool.get()?;
        let mut hasher = Sha256::new();
        hasher.update(email.as_bytes());
        let email_hash = hex::encode(hasher.finalize());
        let user: User = conn.query_row(
            "SELECT id, email_hash, email_enc, password_hash, created_at FROM users WHERE email_hash=?1",
            params![email_hash],
            |r| Ok(User{ id: r.get(0)?, email_hash: r.get(1)?, email_enc: r.get(2)?, password_hash: r.get(3)?, created_at: r.get(4)? })
        )?;
        if !verify(password, &user.password_hash)? { anyhow::bail!("invalid credentials"); }
        let exp = (Utc::now() + Duration::hours(24)).timestamp() as usize;
        // Try decrypt with enc_secret; if it fails, try jwt_secret then migrate
        let email_bytes = match crate::utils::decrypt(&self.enc_secret, &user.email_enc) {
            Ok(b) => b,
            Err(_) => {
                let legacy = crate::utils::decrypt(&self.jwt_secret, &user.email_enc)?;
                let re = crate::utils::encrypt(&self.enc_secret, &legacy)?;
                conn.execute("UPDATE users SET email_enc=?1 WHERE id=?2", params![re, user.id])?;
                legacy
            }
        };
        let email_plain = String::from_utf8(email_bytes)?;
        let claims = Claims { sub: email_plain, exp };
        let token = encode(&Header::new(Algorithm::HS256), &claims, &EncodingKey::from_secret(&self.jwt_secret))?;
        Ok(token)
    }

    pub fn verify_token(&self, token: String) -> Result<bool> {
        let _data = decode::<Claims>(&token, &DecodingKey::from_secret(&self.jwt_secret), &Validation::new(Algorithm::HS256))?;
        Ok(true)
    }

    pub fn set_subscription_status(&self, email: String, status: String) -> Result<()> {
        let conn = self.pool.get()?;
        let mut hasher = Sha256::new();
        hasher.update(email.as_bytes());
        let email_hash = hex::encode(hasher.finalize());
        let uid: i64 = conn.query_row("SELECT id FROM users WHERE email_hash=?1", params![email_hash], |r| r.get(0))?;
        let now = Utc::now().timestamp();
        conn.execute(
            "INSERT INTO subscriptions(user_id,status,updated_at) VALUES(?1,?2,?3)
             ON CONFLICT(user_id) DO UPDATE SET status=excluded.status, updated_at=excluded.updated_at",
            params![uid, status, now],
        )?;
        Ok(())
    }

    pub fn get_subscription_status(&self, email: String) -> Result<String> {
        let conn = self.pool.get()?;
        let mut hasher = Sha256::new();
        hasher.update(email.as_bytes());
        let email_hash = hex::encode(hasher.finalize());
        let uid: i64 = conn.query_row("SELECT id FROM users WHERE email_hash=?1", params![email_hash], |r| r.get(0))?;
        let status: Option<String> = conn.query_row(
            "SELECT status FROM subscriptions WHERE user_id=?1",
            params![uid],
            |r| r.get(0)
        ).optional()?;
        Ok(status.unwrap_or_else(|| "inactive".to_string()))
    }

    pub fn whoami(&self, token: String) -> Result<String> {
        let data = decode::<Claims>(&token, &DecodingKey::from_secret(&self.jwt_secret), &Validation::new(Algorithm::HS256))?;
        Ok(data.claims.sub)
    }

    pub fn delete_account(&self, email: String) -> Result<bool> {
        let conn = self.pool.get()?;
        let mut hasher = Sha256::new();
        hasher.update(email.as_bytes());
        let email_hash = hex::encode(hasher.finalize());
        let tx = conn.unchecked_transaction()?;
        let uid_opt: Option<i64> = tx.query_row(
            "SELECT id FROM users WHERE email_hash=?1",
            params![email_hash],
            |r| r.get(0)
        ).optional()?;
        if let Some(uid) = uid_opt {
            tx.execute("DELETE FROM subscriptions WHERE user_id=?1", params![uid])?;
            tx.execute("DELETE FROM users WHERE id=?1", params![uid])?;
            tx.commit()?;
            Ok(true)
        } else {
            Ok(false)
        }
    }
}

#[derive(Serialize, Deserialize)]
pub struct RegisterRequest { pub email: String, pub password: String }
#[derive(Serialize, Deserialize)]
pub struct LoginRequest { pub email: String, pub password: String }
#[derive(Serialize, Deserialize)]
pub struct TokenRequest { pub token: String }
#[derive(Serialize, Deserialize)]
pub struct StatusRequest { pub email: String }
