// @ts-check
import { defineConfig } from 'astro/config';

// https://astro.build/config
export default defineConfig({
  // Static output (the default): `npm run build` writes plain files to dist/,
  // which the Rust server serves and the Tauri app will bundle.
  vite: {
    server: {
      // During `npm run dev`, send /api requests to the Rust server.
      proxy: { '/api': 'http://localhost:3000' },
    },
  },
});
