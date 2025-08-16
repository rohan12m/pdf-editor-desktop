import React from 'react'
import { isTauri } from '../api/env'

export default function TauriGuard({ children, fallback }){
  if(!isTauri){
    return fallback || <div className="text-sm text-amber-700 bg-amber-50 p-2 rounded">Running in web preview. Backend features are disabled — build the desktop app to use them.</div>
  }
  return children
}
