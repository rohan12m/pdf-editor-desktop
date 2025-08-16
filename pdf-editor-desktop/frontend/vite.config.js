import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'

export default defineConfig({
  plugins: [react({ jsxRuntime: 'classic' })],
  esbuild: { loader: 'jsx', include: /src\/.*\.js?x$/ },
  server: {
    host: true,
    port: 12000,
    hmr: { clientPort: 12000 },
    cors: true,
    allowedHosts: true
  }
})
