import React, { useState } from 'react'
import { Document, Page, pdfjs } from 'react-pdf'

pdfjs.GlobalWorkerOptions.workerSrc = `https://unpkg.com/pdfjs-dist@4.6.82/build/pdf.worker.min.js`

export default function PDFViewer({ url }){
  const [numPages, setNumPages] = useState(null)

  return (
    <div>
      <Document file={url} onLoadSuccess={({ numPages })=>setNumPages(numPages)}>
        {Array.from({ length: numPages||0 }, (_,i)=>
          <div key={i} className="mb-4 border shadow">
            <Page pageNumber={i+1} renderAnnotationLayer width={700} renderTextLayer />
          </div>
        )}
      </Document>
    </div>
  )
}
