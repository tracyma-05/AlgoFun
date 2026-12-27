import { defineConfig, loadEnv } from 'vite';
import react from '@vitejs/plugin-react';
import { VitePWA } from 'vite-plugin-pwa';

export default defineConfig(({ mode }) => {
  const env = loadEnv(mode, '.', 'VITE_');
  // To serve it under a sub-path: VITE_BASE=/algofun/
  const base = env.VITE_BASE || '/';
  return {
    base,
    plugins: [
      react(),
      VitePWA({
        registerType: 'prompt',
        manifest: {
          id: base,
          name: 'AlgoFun · 看得见的算法',
          short_name: 'AlgoFun',
          description: '一步步看算法怎么工作',
          lang: 'zh-CN',
          theme_color: '#4f46e5',
          background_color: '#f5f6fa',
          display: 'standalone',
          start_url: base,
          scope: base,
          icons: [
            { src: 'pwa-192.png', sizes: '192x192', type: 'image/png' },
            { src: 'pwa-512.png', sizes: '512x512', type: 'image/png' },
            { src: 'pwa-maskable-512.png', sizes: '512x512', type: 'image/png', purpose: 'maskable' },
          ],
        },
        workbox: {
          // Everything there is: the page needs no server once it has been loaded.
          globPatterns: ['**/*.{js,css,html,svg,wasm}', 'apple-touch-icon.png'],
          maximumFileSizeToCacheInBytes: 8 * 1024 * 1024,
          navigateFallback: `${base}index.html`,
        },
      }),
    ],
    build: { target: 'es2023' },
    worker: { format: 'es' },
    server: { port: 5176, strictPort: true },
    preview: { port: 5176, strictPort: true },
  };
});
