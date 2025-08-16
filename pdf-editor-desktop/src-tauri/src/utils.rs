use aes_gcm::{Aes256Gcm, aead::{Aead, KeyInit}, Nonce};
use hkdf::Hkdf;
use sha2::Sha256;
use rand::RngCore;
use base64::{engine::general_purpose, Engine as _};

pub fn derive_key(master: &[u8], salt: &[u8]) -> [u8; 32] {
    let hk = Hkdf::<Sha256>::new(Some(salt), master);
    let mut okm = [0u8; 32];
    hk.expand(b"pdf-editor-key", &mut okm).expect("hkdf expand");
    okm
}

pub fn random_bytes(n: usize) -> Vec<u8> {
    let mut buf = vec![0u8; n];
    rand::thread_rng().fill_bytes(&mut buf);
    buf
}

pub fn encrypt(master: &[u8], plaintext: &[u8]) -> anyhow::Result<String> {
    let salt = random_bytes(16);
    let key = derive_key(master, &salt);
    let cipher = Aes256Gcm::new_from_slice(&key)?;
    let nonce_bytes = random_bytes(12);
    let nonce = Nonce::from_slice(&nonce_bytes);
    let ciphertext = cipher.encrypt(nonce, plaintext)?;
    let mut out = Vec::new();
    out.extend_from_slice(&salt);
    out.extend_from_slice(&nonce_bytes);
    out.extend_from_slice(&ciphertext);
    Ok(general_purpose::STANDARD_NO_PAD.encode(out))
}

pub fn decrypt(master: &[u8], b64: &str) -> anyhow::Result<Vec<u8>> {
    let data = general_purpose::STANDARD_NO_PAD.decode(b64)?;
    if data.len() < 16 + 12 + 16 { // salt + nonce + tag
        anyhow::bail!("invalid data");
    }
    let (salt, rest) = data.split_at(16);
    let (nonce_bytes, ct) = rest.split_at(12);
    let key = derive_key(master, salt);
    let cipher = Aes256Gcm::new_from_slice(&key)?;
    let nonce = Nonce::from_slice(nonce_bytes);
    let pt = cipher.decrypt(nonce, ct)?;
    Ok(pt)
}
