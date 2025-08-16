import React, { useEffect, useState } from 'react'

export function toast(message, type='info'){
  window.dispatchEvent(new CustomEvent('app-toast', { detail: { message, type, id: Date.now() } }))
}

export function ToastHost(){
  const [toasts, setToasts] = useState([])
  useEffect(()=>{
    function onEvt(e){
      const t = e.detail
      setToasts(prev => [...prev, t])
      setTimeout(()=>{
        setToasts(prev => prev.filter(x => x.id != t.id))
      }, 3500)
    }
    window.addEventListener('app-toast', onEvt)
    return ()=>window.removeEventListener('app-toast', onEvt)
  },[])
  return (
    React.createElement('div', { className: 'fixed z-50 bottom-4 right-4 space-y-2' },
      toasts.map(t => React.createElement('div', {
        key: t.id,
        className: `px-4 py-2 rounded shadow text-white ${t.type==='error'?'bg-red-600':(t.type==='success'?'bg-emerald-600':'bg-gray-800')}`
      }, t.message))
    )
  )
}
