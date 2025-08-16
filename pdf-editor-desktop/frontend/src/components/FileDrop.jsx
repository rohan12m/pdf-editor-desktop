import React, { useRef } from 'react'

export default function FileDrop({ onFiles }){
  const ref = useRef(null)
  function onDragOver(e){ e.preventDefault() }
  function onDrop(e){ e.preventDefault(); const files = Array.from(e.dataTransfer.files); onFiles?.(files) }
  return (
    <label ref={ref} onDragOver={onDragOver} onDrop={onDrop} className="block border-2 border-dashed rounded-md text-center text-sm text-gray-500 hover:border-indigo-400 hover:bg-indigo-50/30 transition-colors cursor-pointer">
      <div className="p-6">
        <div className="font-medium mb-1">Drag & drop files here</div>
        <div className="text-xs text-gray-400">or click to browse</div>
      </div>
      <input type="file" accept="application/pdf" className="hidden" onChange={(e)=>onFiles?.(Array.from(e.target.files||[]))} />
    </label>
  )
}
