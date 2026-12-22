// @ts-check
import { defineConfig } from 'astro/config';

// Set by `tauri android dev`: the Mac's Wi-Fi address, which the phone can reach.
const tauriHost = process.env.TAURI_DEV_HOST;

// https://astro.build/config
export default defineConfig({
  // Static output (the default): `npm run build` writes plain files to dist/,
  // which the Rust server serves and the Tauri app bundles.
  vite: {
    server: {
      // During `npm run dev`, send /api requests to the Rust server.
      proxy: { '/api': 'http://localhost:3000' },
      // Live reload uses a WebSocket. On the phone the page's address is
      // tauri.localhost, which can't carry WebSockets, so connect straight to the Mac.
      hmr: tauriHost ? { protocol: 'ws', host: tauriHost, port: 1421 } : undefined,
    },
  },
});
