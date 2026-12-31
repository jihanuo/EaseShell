import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'
export default defineConfig({
  plugins: [vue()],
  // Avoid crawling native build trees and local test artifacts for HTML entry points.
  optimizeDeps: { entries: ['index.html', 'tests/files.html', 'tests/terminal.html'] },
  server: {
    host: '127.0.0.1',
    port: 1420,
    strictPort: true,
    watch: {
      ignored: ['**/target/**', '**/artifacts/**', '**/.local/**', '**/.venv/**', '**/src-tauri/gen/**'],
    },
  },
  build: { target: 'es2022' },
})
