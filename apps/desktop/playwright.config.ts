import { defineConfig, devices } from '@playwright/test';

const url = 'http://localhost:1430';

export default defineConfig({
  testDir: 'e2e/browser',
  outputDir: '../../target/playwright',
  forbidOnly: !!process.env.CI,
  use: { baseURL: url },
  projects: [{ name: 'chromium', use: devices['Desktop Chrome'] }],
  webServer: {
    command: 'pnpm exec vite --mode browser-test --port 1430 --strictPort',
    url,
    reuseExistingServer: false,
  },
});
