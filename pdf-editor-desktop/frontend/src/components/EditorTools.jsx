import React, { useState } from 'react'
import { PDFDocument, rgb, StandardFonts } from 'pdf-lib'

export default function EditorTools({ file, onExport }){
  const [text, setText] = useState('')

  async function addText(){
    if(!file) return
    const arrayBuffer = await file.arrayBuffer()
    const doc = await PDFDocument.load(arrayBuffer)
    const pages = doc.getPages()
    const font = await doc.embedFont(StandardFonts.Helvetica)
    const first = pages[0]
    first.drawText(text||'Hello', { x: 50, y: first.getHeight() - 80, size: 24, color: rgb(0,0,0), font })
    const pdfBytes = await doc.save()
    const blob = new Blob([pdfBytes], { type: 'application/pdf' })
    onExport(blob)
  }

  return (
    <div className="space-y-2">
      <div>
        <label className="block text-xs text-gray-500 mb-1">Text</label>
        <input className="w-full border p-2 rounded focus:outline-none focus:ring-2 focus:ring-indigo-500" placeholder="Text to add" value={text} onChange={e=>setText(e.target.value)} />
      </div>
      <button className="w-full px-3 py-2 bg-emerald-600 hover:bg-emerald-700 text-white rounded disabled:opacity-50" onClick={addText} disabled={!file}>Add Text to First Page</button>
      {!file && <div className="text-xs text-gray-400">Open a PDF first.</div>}
    </div>
  )
}
