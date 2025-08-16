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
        setToasts(prev => prev.filter(x => x.id !== t.id))
      }, 3500)
    }
    window.addEventListener('app-toast', onEvt)
    return ()=>window.removeEventListener('app-toast', onEvt)
  },[])
  return (
    <div className=fixed
