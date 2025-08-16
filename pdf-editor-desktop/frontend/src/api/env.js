export const isTauri = typeof window !== 'undefined' && typeof window.__TAURI_IPC__ === 'function'
