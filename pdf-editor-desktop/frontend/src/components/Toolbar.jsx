import React, { useState } from 'react'
import { invoke } from '../api/tauri'

export default function Toolbar(){
  const [status, setStatus] = useState('')

  async function merge(){
    try{
      const { open, save } = await import('@tauri-apps/api/dialog')
      const inputs = await open({ multiple: true, filters: [{ name: 'PDF', extensions: ['pdf'] }] })
      if(!inputs || (Array.isArray(inputs) && inputs.length===0)) return
      const output = await save({ filters: [{ name: 'PDF', extensions: ['pdf'] }], defaultPath: 'merged.pdf' })
      if(!output) return
      await invoke('cmd_merge', { req: { inputs: Array.isArray(inputs)? inputs: [inputs], output } })
      setStatus(`Merged to ${output}`)
    }catch(e){ setStatus(String(e)) }
  }

  async function rotate(){
    try{
      const { open, save } = await import('@tauri-apps/api/dialog')
      const input = await open({ filters: [{ name: 'PDF', extensions: ['pdf'] }] })
      if(!input) return
      const output = await save({ filters: [{ name: 'PDF', extensions: ['pdf'] }], defaultPath: 'rotated.pdf' })
      if(!output) return
      const rotation = 90
      await invoke('cmd_rotate', { req: { input, output, rotation } })
      setStatus(`Rotated 90° -> ${output}`)
    }catch(e){ setStatus(String(e)) }
  }

  async function compress(){
    try{
      const { open, save } = await import('@tauri-apps/api/dialog')
      const input = await open({ filters: [{ name: 'PDF', extensions: ['pdf'] }] })
      if(!input) return
      const output = await save({ filters: [{ name: 'PDF', extensions: ['pdf'] }], defaultPath: 'compressed.pdf' })
      if(!output) return
      const quality = 'ebook'
      await invoke('cmd_compress', { req: { input, output, quality } })
      setStatus(`Compressed (${quality}) -> ${output}`)
    }catch(e){ setStatus(String(e)) }
  }

  return (
    <div className="space-y-2">
      <button className="w-full px-3 py-2 bg-blue-600 text-white rounded" onClick={merge}>Merge PDFs</button>
      <button className="w-full px-3 py-2 bg-gray-700 text-white rounded" onClick={rotate}>Rotate 90°</button>
      <button className="w-full px-3 py-2 bg-emerald-600 text-white rounded" onClick={compress}>Compress</button>
      <div className="text-xs text-gray-500 whitespace-pre-wrap">{status}</div>
    </div>
  )
}
