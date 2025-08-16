export async function invoke(cmd, payload){
  if (typeof window !== 'undefined' && typeof window.__TAURI_IPC__ === 'function') {
    const mod = await import('@tauri-apps/api/tauri')
    return mod.invoke(cmd, payload)
  }
  throw new Error('Tauri backend is not available in web preview. Build/run the desktop app to use native features.')
}
