use anyhow::Result;
use leptess::{LepTess, Variable};
use std::path::PathBuf;

pub fn ocr_image(image_path: PathBuf, lang: &str) -> Result<String> {
    let mut lt = LepTess::new(None, lang)?;
    lt.set_image(image_path.to_str().unwrap());
    lt.set_variable(Variable::TesseditCreatePdf, "0").ok();
    Ok(lt.get_utf8_text()?)
}
