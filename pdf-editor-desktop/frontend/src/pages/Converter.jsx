import React, { useState } from 'react'
import { invoke } from '../api/tauri'

export default function Converter(){
  const [file, setFile] = useState(null)
  const [target, setTarget] = useState('docx')
  const [log, setLog] = useState('')

  async function convert(){
    if(!file) return
    try{
      // Save file to temp and call backend office_to_pdf or pdf_to_office accordingly
      const arrayBuffer = await file.arrayBuffer()
      const tmp = await window.showSaveFilePicker ? null : null
      const path = file.name // In Tauri, you'd use fs.writeFile; here we just demo by path
      setLog('Conversion requires Tauri runtime with filesystem access and LibreOffice installed.')
    }catch(e){ setLog(String(e)) }
  }

  return (
    <div className="max-w-xl mx-auto p-4 space-y-3">
      <h2 className="text-lg font-semibold">Convert</h2>
      <div className="space-y-2">
        <input type="file" onChange={e=>setFile(e.target.files[0])} />
        <select value={target} onChange={e=>setTarget(e.target.value)} className="border p-2 rounded">
          <option value="docx">PDF → DOCX</option>
          <option value="xlsx">PDF → XLSX</option>
          <option value="pptx">PDF → PPTX</option>
        </select>
        <button className="px-3 py-2 bg-blue-600 text-white rounded" onClick={convert}>Convert</button>
      </div>
      <pre className="text-sm bg-gray-100 dark:bg-gray-800 p-2 rounded whitespace-pre-wrap">{log}</pre>
    </div>
  )
}
