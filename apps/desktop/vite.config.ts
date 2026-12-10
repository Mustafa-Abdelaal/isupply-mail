import react from '@vitejs/plugin-react';
import type { Plugin } from 'vite';
import { configDefaults, defineConfig } from 'vitest/config';

// Browser tests have no Rust side, so the page gets the mock bridge before the app starts.
const mockBridge: Plugin = {
  name: 'mock-tauri-bridge',
  transformIndexHtml: () => [
    {
      tag: 'script',
      attrs: { type: 'module', src: '/src/test/browser-entry.ts' },
      injectTo: 'head-prepend',
    },
  ],
};

export default defineConfig(({ mode }) => ({
  plugins: [react(), mode === 'browser-test' && mockBridge],
  clearScreen: false,
  server: { port: 1420, strictPort: true },
  // e2e/ belongs to Playwright and WebdriverIO.
  test: { environment: 'jsdom', exclude: [...configDefaults.exclude, 'e2e/**'] },
}));
