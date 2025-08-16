PDF Editor Desktop (Tauri + React + Rust)

Overview
- Cross-platform desktop PDF editor for students and SMBs
- Local-only storage (GDPR-friendly)
- Auth + local subscriptions, Stripe Checkout overlay
- PDF tools: view, annotate (frontend), merge/split/rotate/reorder/watermark, encrypt/decrypt, compress, convert, OCR

Requirements
- Node 18+, Rust toolchain, Tauri prerequisites per OS
- System tools recommended: qpdf, ghostscript (gs), poppler (pdftoppm), ImageMagick (convert), LibreOffice (soffice/libreoffice), Tesseract OCR

Setup
1) Install deps
- macOS (brew):
  brew install qpdf ghostscript poppler imagemagick tesseract libreoffice
- Ubuntu/Debian:
  sudo apt-get update && sudo apt-get install -y qpdf ghostscript poppler-utils imagemagick tesseract-ocr libreoffice
- Windows (chocolatey):
  choco install qpdf ghostscript poppler imagemagick tesseract libreoffice-fresh

2) Install Rust + Tauri deps: https://tauri.app

3) Install frontend
  cd frontend
  npm install

Run (dev)
- Frontend: npm run dev
- Tauri app: from repo root run
  cargo tauri dev

Security
- Passwords hashed with bcrypt
- JWT stored in memory/localStorage; rotate secret stored in SQLite kv table
- All data stored locally under OS data dir (e.g., ~/Library/Application Support/PdfEditor)

Stripe
- Use a hosted Checkout session and capture success URL in the app; poll or set subscription status locally.

Notes
- Some features depend on system CLIs; ensure they are installed.
