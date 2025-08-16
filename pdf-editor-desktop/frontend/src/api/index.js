import { invoke } from './tauri'

export const api = {
  register: (email, password) => invoke('cmd_register', { req: { email, password } }),
  login: (email, password) => invoke('cmd_login', { req: { email, password } }),
  verify: (token) => invoke('cmd_verify_token', { req: { token } }),
  whoami: (token) => invoke('cmd_whoami', { req: { token } }),
  deleteAccount: (email) => invoke('cmd_delete_account', { req: { email } }),
  subscription: (email) => invoke('cmd_get_subscription', { req: { email } }),
  setSubscription: (email, status) => invoke('cmd_set_subscription', { req: { email, status } }),
  merge: (inputs, output) => invoke('cmd_merge', { req: { inputs, output } }),
  split: (input, outputDir) => invoke('cmd_split', { req: { input, outputDir } }),
  rotate: (input, output, rotation) => invoke('cmd_rotate', { req: { input, output, rotation } }),
  reorder: (input, output, order) => invoke('cmd_reorder', { req: { input, output, order } }),
  watermark: (input, stampPdf, output) => invoke('cmd_watermark', { req: { input, stampPdf, output } }),
  encrypt: (input, output, password) => invoke('cmd_encrypt', { req: { input, output, password } }),
  decrypt: (input, output, password) => invoke('cmd_decrypt', { req: { input, output, password } }),
  compress: (input, output, quality) => invoke('cmd_compress', { req: { input, output, quality } }),
  pdfToImages: (input, outputDir, dpi, format) => invoke('cmd_pdf_to_images', { req: { input, outputDir, dpi, format } }),
  imagesToPdf: (inputs, output) => invoke('cmd_images_to_pdf', { req: { inputs, output } }),
  officeToPdf: (input, outputDir) => invoke('cmd_office_to_pdf', { req: { input, outputDir } }),
  pdfToOffice: (input, output, target) => invoke('cmd_pdf_to_office', { req: { input, output, target } }),
  ocr: (imagePath, lang='eng') => invoke('cmd_ocr', { req: { imagePath, lang } }),
}
