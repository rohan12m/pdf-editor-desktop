import React, { useEffect, useState } from 'react'
import { Outlet } from 'react-router-dom'
import { ToastHost } from './ui/toast.jsx'

export default function App() {
  const [dark, setDark] = useState(()=>localStorage.getItem('dark')==='1')
  useEffect(()=>{
    document.documentElement.classList.toggle('dark', dark)
    localStorage.setItem('dark', dark ? '1':'0')
  },[dark])

  return (
    <div className="min-h-screen flex flex-col">
      <header className="px-4 py-3 border-b border-gray-200 dark:border-gray-800 flex items-center justify-between bg-white/60 dark:bg-gray-900/60 backdrop-blur sticky top-0 z-40">
        <div className="flex items-center gap-3">
          <div className="w-8 h-8 rounded bg-indigo-600 text-white grid place-items-center font-bold">P</div>
          <div>
            <div className="font-semibold leading-none">PDF Editor</div>
            <div className="text-xs text-gray-500 leading-none">Local-first, private</div>
          </div>
        </div>
        <div className="flex gap-2 items-center">
          <button className="px-2 py-1 text-sm rounded border" onClick={()=>setDark(d=>!d)}>{dark?'Light':'Dark'} Mode</button>
        </div>
      </header>
      <main className="flex-1">
        <Outlet />
      </main>
      <ToastHost />
    </div>
  )
}
