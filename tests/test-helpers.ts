// Type definitions for Playwright tests
// Provides better IDE support and type safety

import type { Page, Locator, expect } from '@playwright/test';

/**
 * Workspace object as returned by the Tauri backend
 */
export interface Workspace {
  id: string;
  path: string;
  status: string | Record<string, unknown>;
}

/**
 * Helper type for test expectations
 */
export type TestExpect = typeof expect;

/**
 * Common selectors used across tests
 */
export const selectors = {
  // Main elements
  heading: 'h1',
  subtitle: '.subtitle',
  mainContainer: '.container',
  contentSection: '.content',
  
  // Buttons
  primaryButton: 'button.btn-primary',
  closeButton: '.btn-close',
  
  // Cards and lists
  card: '.card',
  workspaceList: '.workspace-list',
  workspaceItem: '.workspace-list li',
  emptyMessage: '.empty',
  errorMessage: '.error',
  
  // Features
  featuresContainer: '.features',
  featureItem: '.feature-item',
  featureIcon: '.icon',
  
  // Workspace elements
  workspaceHeader: '.workspace-header',
  workspacePath: '.workspace-list strong',
  workspaceStatus: '.status',
} as const;

/**
 * Common test utilities
 */
export const testUtils = {
  /**
   * Wait for the app to be fully loaded
   */
  async waitForAppLoad(page: Page): Promise<void> {
    await page.goto('/');
    await page.waitForLoadState('networkidle');
  },
  
  /**
   * Get workspace count
   */
  async getWorkspaceCount(page: Page): Promise<number> {
    const items = page.locator(selectors.workspaceItem);
    return await items.count();
  },
  
  /**
   * Check if empty message is visible
   */
  async hasWorkspaces(page: Page): Promise<boolean> {
    const emptyMessage = page.locator(selectors.emptyMessage);
    const isVisible = await emptyMessage.isVisible().catch(() => false);
    return !isVisible;
  },
  
  /**
   * Handle confirm dialogs
   */
  setupConfirmHandler(page: Page, accept: boolean = true): void {
    page.on('dialog', async (dialog) => {
      if (dialog.type() === 'confirm') {
        if (accept) {
          await dialog.accept();
        } else {
          await dialog.dismiss();
        }
      }
    });
  },
};

/**
 * Feature card data for validation
 */
export const featureCards = [
  {
    icon: '💻',
    title: 'Local Mode',
    description: 'Manage local kilo serve instances',
  },
  {
    icon: '🌐',
    title: 'Remote Servers',
    description: 'Connect via SSH to remote machines',
  },
  {
    icon: '🔐',
    title: 'Secure Storage',
    description: 'OS keyring credential management',
  },
] as const;
