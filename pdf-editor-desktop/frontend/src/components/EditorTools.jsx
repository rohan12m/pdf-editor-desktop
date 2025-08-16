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
        <input className="w-full border p-2 rounded" placeholder="Text to add" value={text} onChange={e=>setText(e.target.value)} />
      </div>
      <button className="w-full px-3 py-2 bg-green-600 text-white rounded" onClick={addText}>Add Text to First Page</button>
    </div>
  )
}
