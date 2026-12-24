import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import { resolve } from 'node:path';

export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: '127.0.0.1',
    watch: {
      // Tauri 官方模板约定：Rust 编译产物由 tauri dev 自己监听，Windows 上 Vite 监视 target 会 EBUSY
      ignored: ['**/src-tauri/**'],
    },
  },
  build: {
    rollupOptions: {
      input: {
        main: resolve(import.meta.dirname, 'index.html'),
        clipboard: resolve(import.meta.dirname, 'clipboard.html'),
        settings: resolve(import.meta.dirname, 'settings.html'),
        format: resolve(import.meta.dirname, 'format.html'),
      },
    },
  },
});
