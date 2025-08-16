import React, { useState } from 'react'
import { Document, Page, pdfjs } from 'react-pdf'

pdfjs.GlobalWorkerOptions.workerSrc = `https://unpkg.com/pdfjs-dist@4.6.82/build/pdf.worker.min.js`

export default function PDFViewer({ url }){
  const [numPages, setNumPages] = useState(null)

  return (
    <div className="space-y-4">
      <Document file={url} onLoadSuccess={({ numPages })=>setNumPages(numPages)}>
        {Array.from({ length: numPages||0 }, (_,i)=>
          <div key={i} className="mb-4 rounded border shadow-sm bg-white dark:bg-gray-900">
            <div className="px-3 py-2 text-xs text-gray-500 border-b">Page {i+1} / {numPages}</div>
            <div className="p-3 grid place-items-center">
              <Page pageNumber={i+1} renderAnnotationLayer width={760} renderTextLayer />
            </div>
          </div>
        )}
      </Document>
    </div>
  )
}
