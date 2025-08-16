import React, { useEffect, useState } from 'react'
import FileDrop from '../components/FileDrop'
import TauriGuard from '../components/TauriGuard'
import Toolbar from '../components/Toolbar'
import PDFViewer from '../components/PDFViewer'
import EditorTools from '../components/EditorTools'

export default function Dashboard(){
  const [file, setFile] = useState(null)
  const [pdfUrl, setPdfUrl] = useState(null)

  function onFile(f){
    setFile(f)
    setPdfUrl(URL.createObjectURL(f))
  }

  function handleExport(blob){
    const url = URL.createObjectURL(blob)
    setPdfUrl(url)
  }

  return (
    <div className="flex">
      <div className="w-72 border-r p-3 space-y-3">
        <div>
          <label className="block text-sm font-medium mb-1">Open PDF</label>
          <input className="mb-2" type="file" accept="application/pdf" onChange={e=>onFile(e.target.files[0])} />
          <FileDrop onFiles={(files)=>onFile(files[0])} />
        </div>
        <TauriGuard>
          <Toolbar pdfFile={file} />
        </TauriGuard>
        <div className="pt-4 border-t">
          <EditorTools file={file} onExport={handleExport} />
        </div>
      </div>
      <div className="flex-1 p-3">
        {pdfUrl ? <PDFViewer url={pdfUrl} /> : <div className="text-gray-500">Drop or open a PDF to start.</div>}
      </div>
    </div>
  )
}
