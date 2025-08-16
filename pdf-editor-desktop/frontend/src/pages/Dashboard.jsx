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
    <div className="flex h-[calc(100vh-60px)]">
      <aside className="w-80 border-r p-4 space-y-4 bg-gray-50 dark:bg-gray-900/40">
        <div className="space-y-2">
          <label className="block text-sm font-medium mb-1">Open PDF</label>
          <input className="mb-2 w-full text-sm" type="file" accept="application/pdf" onChange={e=>onFile(e.target.files[0])} />
          <FileDrop onFiles={(files)=>onFile(files[0])} />
        </div>
        <div className="space-y-2">
          <div className="text-xs uppercase text-gray-500">Quick Tools</div>
          <TauriGuard>
            <Toolbar pdfFile={file} />
          </TauriGuard>
        </div>
        <div className="pt-4 border-t">
          <div className="text-xs uppercase text-gray-500 mb-2">Annotate</div>
          <EditorTools file={file} onExport={handleExport} />
        </div>
      </aside>
      <section className="flex-1 p-6 overflow-auto bg-white dark:bg-gray-950">
        {pdfUrl ? (
          <div className="mx-auto max-w-[900px]">
            <PDFViewer url={pdfUrl} />
          </div>
        ) : (
          <div className="h-full grid place-items-center text-gray-500">
            <div className="text-center">
              <div className="text-2xl font-semibold mb-2">Drop or open a PDF to start</div>
              <div className="text-sm">Use the panel on the left for quick tasks like merge or rotate.</div>
            </div>
          </div>
        )}
      </section>
    </div>
  )
}
