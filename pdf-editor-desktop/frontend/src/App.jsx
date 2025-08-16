import React, { useEffect, useState } from 'react'
import { Outlet, useNavigate } from 'react-router-dom'

export default function App() {
  const [dark, setDark] = useState(()=>localStorage.getItem('dark')==='1')
  useEffect(()=>{
    document.documentElement.classList.toggle('dark', dark)
    localStorage.setItem('dark', dark ? '1':'0')
  },[dark])

  return (
    <div className="min-h-screen flex flex-col">
      <header className="p-3 border-b border-gray-200 dark:border-gray-800 flex items-center justify-between">
        <h1 className="font-semibold">PDF Editor</h1>
        <div className="flex gap-2 items-center">
          <button className="px-2 py-1 text-sm rounded border" onClick={()=>setDark(d=>!d)}>{dark?'Light':'Dark'} Mode</button>
        </div>
      </header>
      <main className="flex-1">
        <Outlet />
      </main>
    </div>
  )
}
