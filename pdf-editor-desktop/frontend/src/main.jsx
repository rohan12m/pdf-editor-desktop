import React from 'react'
import { createRoot } from 'react-dom/client'
import { createBrowserRouter, RouterProvider } from 'react-router-dom'
import './styles.css'
import App from './App.jsx'
import Login from './pages/Login'
import Dashboard from './pages/Dashboard'
import Converter from './pages/Converter'

const router = createBrowserRouter([
  { path: '/', element: <App />, children: [
    { index: true, element: <Login /> },
    { path: 'dashboard', element: <Dashboard /> },
    { path: 'converter', element: <Converter /> },
  ]}
])

createRoot(document.getElementById('root')).render(
  <React.StrictMode>
    <RouterProvider router={router} />
  </React.StrictMode>
)
