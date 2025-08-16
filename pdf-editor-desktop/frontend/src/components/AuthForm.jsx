import React, { useState } from 'react'
import { invoke } from '../api/tauri'

export default function AuthForm({ onSuccess }){
  const [email, setEmail] = useState('test@example.com')
  const [password, setPassword] = useState('Password123!')
  const [mode, setMode] = useState('login')
  const [message, setMessage] = useState('')

  async function submit(e){
    e.preventDefault()
    try{
      if(mode==='register'){
        await invoke('cmd_register', { req: { email, password } })
        setMessage('Registered. Now login.')
        setMode('login')
        return
      }
      const token = await invoke('cmd_login', { req: { email, password } })
      localStorage.setItem('token', token)
      onSuccess?.()
    }catch(err){ setMessage(String(err)) }
  }

  return (
    <form onSubmit={submit} className="space-y-3">
      <h2 className="text-xl font-semibold">{mode==='login'?'Login':'Register'}</h2>
      <div>
        <label className="block text-sm">Email</label>
        <input value={email} onChange={e=>setEmail(e.target.value)} className="w-full border p-2 rounded" required/>
      </div>
      <div>
        <label className="block text-sm">Password</label>
        <input type="password" value={password} onChange={e=>setPassword(e.target.value)} className="w-full border p-2 rounded" required/>
      </div>
      <button className="px-3 py-2 bg-blue-600 text-white rounded" type="submit">{mode==='login'?'Login':'Create account'}</button>
      <button type="button" className="ml-2 text-sm underline" onClick={()=>setMode(m=>m==='login'?'register':'login')}>
        {mode==='login' ? 'Need an account?' : 'Have an account? Login'}
      </button>
      {message && <div className="text-sm text-red-600">{message}</div>}
    </form>
  )
}
