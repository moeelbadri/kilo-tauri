import { defineConfig, devices } from '@playwright/test';

/**
 * Playwright configuration for Kilo Tauri desktop application
 * @see https://playwright.dev/docs/test-configuration
 */
export default defineConfig({
  testDir: './tests',
  
  // Output directory for test results (separate from HTML report)
  outputDir: './test-results/artifacts',
  
  // Timeout per test
  timeout: 30 * 1000,
  
  // Test execution settings
  fullyParallel: true,
  forbidOnly: !!process.env.CI,
  retries: process.env.CI ? 2 : 0,
  workers: process.env.CI ? 1 : undefined,
  
  // Reporters
  reporter: [
    ['list'],
    ['html', { outputFolder: 'test-results/html' }]
  ],
  
  // Shared settings for all projects
  use: {
    // Base URL for the Tauri dev server
    baseURL: 'http://localhost:1420',
    
    // Collect trace on first retry
    trace: 'on-first-retry',
    
    // Screenshot on failure
    screenshot: 'only-on-failure',
    
    // Video on failure
    video: 'retain-on-failure',
    
    // Timeout for actions
    actionTimeout: 10 * 1000,
  },
  
  // Configure projects for different test modes
  projects: [
    {
      name: 'chromium-headless',
      use: {
        ...devices['Desktop Chrome'],
        viewport: { width: 800, height: 600 },
        headless: true,
      },
    },
    {
      name: 'chromium-headed',
      use: {
        ...devices['Desktop Chrome'],
        viewport: { width: 800, height: 600 },
        headless: false,
      },
    },
  ],
  
  // Web server configuration - start Tauri dev server if not running
  webServer: {
    command: 'npm run dev',
    url: 'http://localhost:1420',
    reuseExistingServer: !process.env.CI,
    timeout: 120 * 1000,
  },
});
