import React, { useState } from 'react'
import { useNavigate } from 'react-router-dom'
import AuthForm from '../components/AuthForm'

export default function Login(){
  const nav = useNavigate()
  return (
    <div className="max-w-md mx-auto p-6">
      <AuthForm onSuccess={()=>nav('/dashboard')} />
    </div>
  )
}
