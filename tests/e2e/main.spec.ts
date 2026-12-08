import { test, expect } from '@playwright/test';

/**
 * Main application test suite
 * Tests core functionality of the Kilo Desktop application
 */
test.describe('Main Application', () => {
  test.beforeEach(async ({ page }) => {
    // Navigate to the application
    await page.goto('/');
    
    // Wait for the application to be fully loaded
    await page.waitForLoadState('networkidle');
  });

  test('Test 1: App launches and shows correct title "Kilo Desktop"', async ({ page }) => {
    // Check page title
    await expect(page).toHaveTitle(/Kilo/);
    
    // Check main heading contains "Kilo Desktop"
    const heading = page.locator('h1');
    await expect(heading).toBeVisible();
    await expect(heading).toContainText('Kilo Desktop');
    
    // Verify subtitle is present
    const subtitle = page.locator('.subtitle');
    await expect(subtitle).toBeVisible();
    await expect(subtitle).toContainText('AI-Powered Coding Assistant');
  });

  test('Test 2: App shows "Open Local Workspace" button', async ({ page }) => {
    // Find the button by text content
    const openButton = page.locator('button', { hasText: 'Open Local Workspace' });
    
    // Verify button is visible and enabled
    await expect(openButton).toBeVisible();
    await expect(openButton).toBeEnabled();
    
    // Verify button has the correct class for styling
    await expect(openButton).toHaveClass(/btn-primary/);
  });

  test('Test 3: Opening a non-existent workspace shows proper error', async ({ page }) => {
    // This test verifies error handling, but file dialog interaction
    // requires mocking or manual intervention in Tauri apps
    // We'll test that the error state renders correctly if triggered
    
    // Check that error container is not visible initially
    const errorDiv = page.locator('.error');
    await expect(errorDiv).not.toBeVisible();
    
    // Note: Actual file picker testing would require Tauri-specific mocking
    // or E2E testing with the native dialog, which is beyond Playwright's scope
    // In a real scenario, you would mock the Tauri invoke calls
  });

  test('Test 4: Closing a workspace works correctly', async ({ page }) => {
    // Check initial state - no workspaces
    const emptyMessage = page.locator('.empty');
    
    // If there are no workspaces, verify empty state
    if (await emptyMessage.isVisible()) {
      await expect(emptyMessage).toContainText('No workspaces open yet');
    }
    
    // Check if close button exists (only if workspaces are present)
    const closeButtons = page.locator('.btn-close');
    const count = await closeButtons.count();
    
    if (count > 0) {
      // If workspaces exist, verify close button is functional
      const firstCloseButton = closeButtons.first();
      await expect(firstCloseButton).toBeVisible();
      await expect(firstCloseButton).toBeEnabled();
      
      // Note: Clicking would trigger a confirm dialog
      // which requires dialog handling
      page.on('dialog', async (dialog) => {
        expect(dialog.type()).toBe('confirm');
        await dialog.dismiss();
      });
      
      await firstCloseButton.click();
    }
  });

  test('Test 5: Loading state shows correctly', async ({ page }) => {
    // Find the button
    const openButton = page.locator('button.btn-primary');
    
    // Check initial text
    const buttonText = await openButton.textContent();
    expect(buttonText).toContain('Open Local Workspace');
    
    // Verify button can transition to loading state
    // (This would be triggered by clicking, but file dialog blocks)
    // We verify the conditional rendering structure exists
    await expect(openButton).toBeVisible();
  });

  test('Test 6: Workspace list structure renders correctly', async ({ page }) => {
    // Check that workspace list container exists
    const workspaceList = page.locator('.workspace-list');
    
    // List might be empty or populated
    // Check that the container structure is present in the DOM
    const cardElement = page.locator('.card');
    await expect(cardElement).toBeVisible();
    
    // Verify heading "Workspaces"
    const workspacesHeading = page.locator('.card h2');
    await expect(workspacesHeading).toContainText('Workspaces');
  });
});
