// Screenshot runner (not part of the regression suite):
//   OUT=../.agents/shots/after BASE_URL=http://127.0.0.1:8791 npx playwright test -c playwright.shots.config.ts
import { defineConfig, devices } from '@playwright/test';

export default defineConfig({
  testDir: './shots',
  timeout: 120_000,
  retries: 0,
  reporter: [['list']],
  use: { baseURL: process.env.BASE_URL || 'http://localhost:8080' },
  projects: [{ name: 'chromium', use: { ...devices['Desktop Chrome'] } }],
});
