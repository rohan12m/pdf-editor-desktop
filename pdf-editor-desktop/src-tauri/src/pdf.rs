use anyhow::Result;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::fs;
use walkdir::WalkDir;

fn run(cmd: &str, args: &[&str]) -> Result<()> {
    let status = Command::new(cmd).args(args).status()?;
    if !status.success() { anyhow::bail!("command failed: {} {:?}", cmd, args); }
    Ok(())
}

fn run_out(cmd: &str, args: &[&str]) -> Result<String> {
    let out = Command::new(cmd).args(args).output()?;
    if !out.status.success() { anyhow::bail!("command failed: {} {:?}", cmd, args); }
    Ok(String::from_utf8_lossy(&out.stdout).to_string())
}

pub fn merge_pdfs(inputs: Vec<PathBuf>, output: PathBuf) -> Result<()> {
    // Use qpdf if available, fallback to ghostscript
    if which::which("qpdf").is_ok() {
        let mut args = vec!["--empty", "--pages"]; 
        for p in &inputs { args.push(p.to_str().unwrap()); }
        args.push("--");
        args.push(output.to_str().unwrap());
        run("qpdf", &args)?;
    } else if which::which("gs").is_ok() {
        let mut args = vec!["-dBATCH","-dNOPAUSE","-q","-sDEVICE=pdfwrite","-sOutputFile="]; 
        let outarg = format!("-sOutputFile={}", output.to_string_lossy());
        args.pop();
        args.push(&outarg);
        for p in &inputs { args.push(p.to_str().unwrap()); }
        run("gs", &args)?;
    } else {
        anyhow::bail!("Neither qpdf nor ghostscript found");
    }
    Ok(())
}

pub fn split_pdf(input: PathBuf, output_dir: PathBuf) -> Result<Vec<PathBuf>> {
    fs::create_dir_all(&output_dir)?;
    let mut files = vec![];
    if which::which("qpdf").is_ok() {
        // Reliable split using qpdf: get number of pages, then extract each page
        let npages_str = run_out("qpdf", &["--show-npages", input.to_str().unwrap()])?;
        let npages: usize = npages_str.trim().parse().unwrap_or(0);
        for i in 1..=npages {
            let out = output_dir.join(format!("page-{:03}.pdf", i));
            run("qpdf", &[
                input.to_str().unwrap(),
                out.to_str().unwrap(),
                "--pages",
                input.to_str().unwrap(),
                &i.to_string(),
                "--"
            ])?;
            files.push(out);
        }
    } else if which::which("pdftk").is_ok() {
        let pattern = output_dir.join("page-%03d.pdf");
        run("pdftk", &[input.to_str().unwrap(), "burst", "output", pattern.to_str().unwrap()])?;
        for entry in WalkDir::new(&output_dir).min_depth(1).max_depth(1) {
            let e = entry?;
            if e.file_type().is_file() && e.path().extension().map(|x| x=="pdf").unwrap_or(false) {
                files.push(e.path().to_path_buf());
            }
        }
        files.sort();
    } else {
        anyhow::bail!("qpdf or pdftk required for split");
    }
    Ok(files)
}

pub fn rotate_pages(input: PathBuf, output: PathBuf, rotation: i32) -> Result<()> {
    // rotation: 90, 180, 270
    if which::which("qpdf").is_ok() {
        // qpdf in.pdf out.pdf --rotate=+90
        let arg = format!("--rotate=+{}", rotation);
        run("qpdf", &[input.to_str().unwrap(), output.to_str().unwrap(), &arg])?;
    } else {
        anyhow::bail!("qpdf required for rotation");
    }
    Ok(())
}

pub fn reorder_pages(input: PathBuf, output: PathBuf, order: Vec<i32>) -> Result<()> {
    // qpdf in.pdf out.pdf --pages in.pdf 3,1,2 --
    if which::which("qpdf").is_ok() {
        let order_str = order.into_iter().map(|n| n.to_string()).collect::<Vec<_>>().join(",");
        run("qpdf", &[
            input.to_str().unwrap(),
            output.to_str().unwrap(),
            "--pages",
            input.to_str().unwrap(),
            &order_str,
            "--"
        ])?;
    } else {
        anyhow::bail!("qpdf required for reordering");
    }
    Ok(())
}

pub fn watermark(input: PathBuf, stamp_pdf: PathBuf, output: PathBuf) -> Result<()> {
    // qpdf in.pdf --overlay stamp.pdf -- out.pdf
    if which::which("qpdf").is_ok() {
        run("qpdf", &[input.to_str().unwrap(), "--overlay", stamp_pdf.to_str().unwrap(), "--", output.to_str().unwrap()])?;
    } else {
        anyhow::bail!("qpdf required for watermark");
    }
    Ok(())
}

pub fn encrypt_pdf(input: PathBuf, output: PathBuf, password: String) -> Result<()> {
    if which::which("qpdf").is_ok() {
        // qpdf --encrypt pwd pwd 256 -- input.pdf output.pdf
        run("qpdf", &["--encrypt", &password, &password, "256", "--", input.to_str().unwrap(), output.to_str().unwrap()])?;
    } else {
        anyhow::bail!("qpdf required for encryption");
    }
    Ok(())
}

pub fn decrypt_pdf(input: PathBuf, output: PathBuf, password: String) -> Result<()> {
    if which::which("qpdf").is_ok() {
        run("qpdf", &["--password", &password, input.to_str().unwrap(), output.to_str().unwrap()])?;
    } else {
        anyhow::bail!("qpdf required for decryption");
    }
    Ok(())
}

pub fn compress_pdf(input: PathBuf, output: PathBuf, quality: &str) -> Result<()> {
    // Use ghostscript for compression
    if which::which("gs").is_ok() {
        let preset = match quality {
            "screen" => "/screen",
            "ebook" => "/ebook",
            "printer" => "/printer",
            "prepress" => "/prepress",
            _ => "/ebook",
        };
        let args = vec![
            "-sDEVICE=pdfwrite",
            "-dCompatibilityLevel=1.4",
            &format!("-dPDFSETTINGS={}", preset),
            "-dNOPAUSE","-dQUIET","-dBATCH",
            &format!("-sOutputFile={}", output.to_string_lossy()),
            input.to_str().unwrap()
        ];
        run("gs", &args)?;
    } else {
        anyhow::bail!("ghostscript required for compression");
    }
    Ok(())
}

pub fn pdf_to_images(input: PathBuf, output_dir: PathBuf, dpi: u32, format: &str) -> Result<Vec<PathBuf>> {
    fs::create_dir_all(&output_dir)?;
    let mut files = vec![];
    if which::which("pdftoppm").is_ok() {
        let prefix = output_dir.join("page");
        let fmt = match format.to_lowercase().as_str() { "png" => "-png", _ => "-jpeg" };
        run("pdftoppm", &["-r", &dpi.to_string(), fmt, input.to_str().unwrap(), prefix.to_str().unwrap()])?;
        for entry in WalkDir::new(&output_dir).min_depth(1).max_depth(1) {
            let e = entry?;
            if e.file_type().is_file() {
                files.push(e.path().to_path_buf());
            }
        }
        files.sort();
    } else {
        anyhow::bail!("pdftoppm (poppler) required");
    }
    Ok(files)
}

pub fn images_to_pdf(inputs: Vec<PathBuf>, output: PathBuf) -> Result<()> {
    // Use ImageMagick convert (or magick convert on Windows)
    if which::which("convert").is_ok() {
        let mut args: Vec<String> = inputs.iter().map(|p| p.to_string_lossy().to_string()).collect();
        args.push(output.to_string_lossy().to_string());
        let args_ref: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
        run("convert", &args_ref)?;
        Ok(())
    } else if which::which("magick").is_ok() {
        let mut args: Vec<String> = vec!["convert".to_string()];
        args.extend(inputs.iter().map(|p| p.to_string_lossy().to_string()));
        args.push(output.to_string_lossy().to_string());
        let args_ref: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
        run("magick", &args_ref)?;
        Ok(())
    } else {
        anyhow::bail!("ImageMagick required (convert or magick)");
    }
}

pub fn office_to_pdf(input: PathBuf, output_dir: PathBuf) -> Result<PathBuf> {
    // LibreOffice headless conversion
    if which::which("soffice").is_ok() || which::which("libreoffice").is_ok() {
        let bin = which::which("soffice").or_else(|_| which::which("libreoffice")).unwrap();
        let args = vec!["--headless","--convert-to","pdf","--outdir", output_dir.to_str().unwrap(), input.to_str().unwrap()];
        run(bin.to_str().unwrap(), &args)?;
        let out = output_dir.join(input.file_stem().unwrap()).with_extension("pdf");
        Ok(out)
    } else { anyhow::bail!("LibreOffice required") }
}

pub fn pdf_to_office(input: PathBuf, output: PathBuf, target: &str) -> Result<PathBuf> {
    // Use soffice --convert-to docx/xlsx/pptx if supported; otherwise, indicate not supported
    let fmt = match target.to_lowercase().as_str() { "docx" => "docx", "xlsx" => "xlsx", "pptx" => "pptx", _ => anyhow::bail!("unsupported target") };
    if which::which("soffice").is_ok() || which::which("libreoffice").is_ok() {
        let bin = which::which("soffice").or_else(|_| which::which("libreoffice")).unwrap();
        let outdir = output.parent().unwrap();
        fs::create_dir_all(outdir)?;
        let args = vec!["--headless","--convert-to", fmt, "--outdir", outdir.to_str().unwrap(), input.to_str().unwrap()];
        run(bin.to_str().unwrap(), &args)?;
        let out = outdir.join(input.file_stem().unwrap()).with_extension(fmt);
        Ok(out)
    } else { anyhow::bail!("LibreOffice required") }
}
