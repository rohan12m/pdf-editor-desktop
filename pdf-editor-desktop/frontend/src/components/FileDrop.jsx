import React, { useRef } from 'react'

export default function FileDrop({ onFiles }){
  const ref = useRef(null)
  function onDragOver(e){ e.preventDefault() }
  function onDrop(e){ e.preventDefault(); const files = Array.from(e.dataTransfer.files); onFiles?.(files) }
  return (
    <div ref={ref} onDragOver={onDragOver} onDrop={onDrop} className="border-2 border-dashed p-6 rounded text-center text-sm text-gray-500">
      Drag & drop files here
    </div>
  )
}
