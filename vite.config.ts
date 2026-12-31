import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'

export default defineConfig(({ mode }) => ({
  plugins: [vue()],
  // Avoid crawling native build trees and local test artifacts for HTML entry points.
  optimizeDeps: { entries: ['index.html', 'tests/files.html', 'tests/terminal.html'] },
  server: {
    host: '127.0.0.1',
    port: mode === 'test' ? 0 : 1420,
    strictPort: mode !== 'test',
    // Inline null overrides get dropped during config merging. Disable watching at the source.
    watch:
      mode === 'test'
        ? null
        : {
            ignored: [
              '**/target/**',
              '**/build/**',
              '**/.gradle/**',
              '**/artifacts/**',
              '**/.local/**',
              '**/.venv/**',
              '**/src-tauri/gen/**',
            ],
          },
    hmr: mode !== 'test',
  },
  build: { target: 'es2022' },
}))
