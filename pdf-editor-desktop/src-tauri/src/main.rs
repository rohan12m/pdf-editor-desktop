#![cfg_attr(all(not(debug_assertions), target_os = "windows"), windows_subsystem = "windows")]

mod utils;
mod auth;
mod pdf;
mod ocr;

use std::path::PathBuf;
use tauri::{Manager};
use serde::{Deserialize, Serialize};
use auth::{AuthState, RegisterRequest, LoginRequest, StatusRequest};

#[tauri::command]
fn cmd_register(state: tauri::State<AuthState>, req: RegisterRequest) -> Result<i64, String> {
    state.register(req.email, req.password).map_err(|e| e.to_string())
}

#[tauri::command]
fn cmd_login(state: tauri::State<AuthState>, req: LoginRequest) -> Result<String, String> {
    state.login(req.email, req.password).map_err(|e| e.to_string())
}

#[derive(Deserialize)]
struct VerifyToken { token: String }
#[tauri::command]
fn cmd_verify_token(state: tauri::State<AuthState>, req: VerifyToken) -> Result<bool, String> {
    state.verify_token(req.token).map_err(|e| e.to_string())
}

#[derive(Deserialize)]
struct WhoamiReq { token: String }
#[tauri::command]
fn cmd_whoami(state: tauri::State<AuthState>, req: WhoamiReq) -> Result<String, String> {
    state.whoami(req.token).map_err(|e| e.to_string())
}

#[tauri::command]
fn cmd_get_subscription(state: tauri::State<AuthState>, req: StatusRequest) -> Result<String, String> {
    state.get_subscription_status(req.email).map_err(|e| e.to_string())
}

#[derive(Deserialize)]
struct SubUpdate { email: String, status: String }
#[tauri::command]
fn cmd_set_subscription(state: tauri::State<AuthState>, req: SubUpdate) -> Result<bool, String> {
    state.set_subscription_status(req.email, req.status).map_err(|e| e.to_string()).map(|_| true)
}

#[derive(Deserialize)]
struct MergeReq { inputs: Vec<String>, output: String }
#[tauri::command]
fn cmd_merge(req: MergeReq) -> Result<bool, String> {
    let inputs = req.inputs.into_iter().map(PathBuf::from).collect();
    let output = PathBuf::from(req.output);
    pdf::merge_pdfs(inputs, output).map_err(|e| e.to_string()).map(|_| true)
}

#[derive(Deserialize)]
struct SplitReq { input: String, output_dir: String }
#[tauri::command]
fn cmd_split(req: SplitReq) -> Result<Vec<String>, String> {
    let files = pdf::split_pdf(PathBuf::from(req.input), PathBuf::from(req.output_dir))
        .map_err(|e| e.to_string())?;
    Ok(files.into_iter().map(|p| p.to_string_lossy().to_string()).collect())
}

#[derive(Deserialize)]
struct RotateReq { input: String, output: String, rotation: i32 }
#[tauri::command]
fn cmd_rotate(req: RotateReq) -> Result<bool, String> {
    pdf::rotate_pages(PathBuf::from(req.input), PathBuf::from(req.output), req.rotation)
        .map_err(|e| e.to_string()).map(|_| true)
}

#[derive(Deserialize)]
struct ReorderReq { input: String, output: String, order: Vec<i32> }
#[tauri::command]
fn cmd_reorder(req: ReorderReq) -> Result<bool, String> {
    pdf::reorder_pages(PathBuf::from(req.input), PathBuf::from(req.output), req.order)
        .map_err(|e| e.to_string()).map(|_| true)
}

#[derive(Deserialize)]
struct WatermarkReq { input: String, stamp_pdf: String, output: String }
#[tauri::command]
fn cmd_watermark(req: WatermarkReq) -> Result<bool, String> {
    pdf::watermark(PathBuf::from(req.input), PathBuf::from(req.stamp_pdf), PathBuf::from(req.output))
        .map_err(|e| e.to_string()).map(|_| true)
}

#[derive(Deserialize)]
struct EncryptReq { input: String, output: String, password: String }
#[tauri::command]
fn cmd_encrypt(req: EncryptReq) -> Result<bool, String> {
    pdf::encrypt_pdf(PathBuf::from(req.input), PathBuf::from(req.output), req.password)
        .map_err(|e| e.to_string()).map(|_| true)
}

#[derive(Deserialize)]
struct DecryptReq { input: String, output: String, password: String }
#[tauri::command]
fn cmd_decrypt(req: DecryptReq) -> Result<bool, String> {
    pdf::decrypt_pdf(PathBuf::from(req.input), PathBuf::from(req.output), req.password)
        .map_err(|e| e.to_string()).map(|_| true)
}

#[derive(Deserialize)]
struct DeleteReq { email: String }
#[tauri::command]
fn cmd_delete_account(state: tauri::State<AuthState>, req: DeleteReq) -> Result<bool, String> {
    state.delete_account(req.email).map_err(|e| e.to_string())
}

#[derive(Deserialize)]
struct CompressReq { input: String, output: String, quality: String }
#[tauri::command]
fn cmd_compress(req: CompressReq) -> Result<bool, String> {
    pdf::compress_pdf(PathBuf::from(req.input), PathBuf::from(req.output), &req.quality)
        .map_err(|e| e.to_string()).map(|_| true)
}

#[derive(Deserialize)]
struct PdfToImagesReq { input: String, output_dir: String, dpi: u32, format: String }
#[tauri::command]
fn cmd_pdf_to_images(req: PdfToImagesReq) -> Result<Vec<String>, String> {
    let files = pdf::pdf_to_images(PathBuf::from(req.input), PathBuf::from(req.output_dir), req.dpi, &req.format)
        .map_err(|e| e.to_string())?;
    Ok(files.into_iter().map(|p| p.to_string_lossy().to_string()).collect())
}

#[derive(Deserialize)]
struct ImagesToPdfReq { inputs: Vec<String>, output: String }
#[tauri::command]
fn cmd_images_to_pdf(req: ImagesToPdfReq) -> Result<bool, String> {
    let inputs = req.inputs.into_iter().map(PathBuf::from).collect();
    pdf::images_to_pdf(inputs, PathBuf::from(req.output)).map_err(|e| e.to_string()).map(|_| true)
}

#[derive(Deserialize)]
struct OfficeToPdfReq { input: String, output_dir: String }
#[tauri::command]
fn cmd_office_to_pdf(req: OfficeToPdfReq) -> Result<String, String> {
    let out = pdf::office_to_pdf(PathBuf::from(req.input), PathBuf::from(req.output_dir)).map_err(|e| e.to_string())?;
    Ok(out.to_string_lossy().to_string())
}

#[derive(Deserialize)]
struct PdfToOfficeReq { input: String, output: String, target: String }
#[tauri::command]
fn cmd_pdf_to_office(req: PdfToOfficeReq) -> Result<String, String> {
    let out = pdf::pdf_to_office(PathBuf::from(req.input), PathBuf::from(req.output), &req.target).map_err(|e| e.to_string())?;
    Ok(out.to_string_lossy().to_string())
}

#[derive(Deserialize)]
struct OcrReq { image_path: String, lang: String }
#[tauri::command]
fn cmd_ocr(req: OcrReq) -> Result<String, String> {
    ocr::ocr_image(PathBuf::from(req.image_path), &req.lang).map_err(|e| e.to_string())
}

fn main() {
    let auth_state = AuthState::init().expect("init auth");

    tauri::Builder::default()
        .manage(auth_state)
        .invoke_handler(tauri::generate_handler![
            cmd_register, cmd_login, cmd_verify_token, cmd_whoami, cmd_delete_account,
            cmd_get_subscription, cmd_set_subscription,
            cmd_merge, cmd_split, cmd_rotate, cmd_reorder, cmd_watermark, cmd_encrypt, cmd_decrypt, cmd_compress,
            cmd_pdf_to_images, cmd_images_to_pdf, cmd_office_to_pdf, cmd_pdf_to_office,
            cmd_ocr
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
