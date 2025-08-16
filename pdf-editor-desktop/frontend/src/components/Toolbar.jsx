import React, { useRef, useState } from 'react'
import { invoke } from '../api/tauri'
import { isTauri } from '../api/env'
import { PDFDocument, degrees } from 'pdf-lib'

export default function Toolbar(){
  const [status, setStatus] = useState('')
  const [downloadUrl, setDownloadUrl] = useState(null)
  const mergeInputRef = useRef(null)
  const rotateInputRef = useRef(null)

  // Desktop (Tauri) actions
  async function mergeNative(){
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

  async function rotateNative(){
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

  async function compressNative(){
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

  // Web fallbacks using pdf-lib
  async function mergeWeb(files){
    try{
      setStatus('Merging in browser...')
      const out = await PDFDocument.create()
      for(const f of files){
        const bytes = new Uint8Array(await f.arrayBuffer())
        const src = await PDFDocument.load(bytes)
        const pages = await out.copyPages(src, src.getPageIndices())
        pages.forEach(p => out.addPage(p))
      }
      const pdfBytes = await out.save({ useObjectStreams: false })
      const blob = new Blob([pdfBytes], { type: 'application/pdf' })
      const url = URL.createObjectURL(blob)
      setDownloadUrl(url)
      setStatus('Merged. Click download below.')
    }catch(e){ setStatus(String(e)) }
  }

  async function rotateWeb(file){
    try{
      setStatus('Rotating in browser...')
      const bytes = new Uint8Array(await file.arrayBuffer())
      const doc = await PDFDocument.load(bytes)
      doc.getPages().forEach(p => p.setRotation(degrees(90)))
      const pdfBytes = await doc.save({ useObjectStreams: false })
      const blob = new Blob([pdfBytes], { type: 'application/pdf' })
      const url = URL.createObjectURL(blob)
      setDownloadUrl(url)
      setStatus('Rotated. Click download below.')
    }catch(e){ setStatus(String(e)) }
  }

  return (
    <div className="space-y-2">
      {isTauri ? (
        <>
          <button className="w-full px-3 py-2 bg-blue-600 text-white rounded hover:bg-blue-700" onClick={mergeNative}>Merge PDFs</button>
          <button className="w-full px-3 py-2 bg-gray-700 text-white rounded hover:bg-gray-800" onClick={rotateNative}>Rotate 90°</button>
          <button className="w-full px-3 py-2 bg-emerald-600 text-white rounded hover:bg-emerald-700" onClick={compressNative}>Compress</button>
        </>
      ) : (
        <>
          <input ref={mergeInputRef} type="file" multiple accept="application/pdf" className="hidden" onChange={e=>{ const files = Array.from(e.target.files||[]); if(files.length) mergeWeb(files) }} />
          <button className="w-full px-3 py-2 bg-blue-600 text-white rounded hover:bg-blue-700" onClick={()=>mergeInputRef.current?.click()}>Merge PDFs (web)</button>
          <input ref={rotateInputRef} type="file" accept="application/pdf" className="hidden" onChange={e=>{ const f = e.target.files?.[0]; if(f) rotateWeb(f) }} />
          <button className="w-full px-3 py-2 bg-gray-700 text-white rounded hover:bg-gray-800" onClick={()=>rotateInputRef.current?.click()}>Rotate 90° (web)</button>
          <div className="text-xs text-gray-500">Compression requires desktop app.</div>
        </>
      )}
      {downloadUrl && (
        <a className="block text-center px-3 py-2 bg-indigo-600 text-white rounded hover:bg-indigo-700" href={downloadUrl} download>Download Result</a>
      )}
      <div className="text-xs text-gray-500 whitespace-pre-wrap">{status}</div>
    </div>
  )
}
