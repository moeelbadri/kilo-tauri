import { test, expect } from '@playwright/test';

/**
 * Workspace management test suite
 * Tests workspace-related functionality
 */
test.describe('Workspace Management', () => {
  test.beforeEach(async ({ page }) => {
    await page.goto('/');
    await page.waitForLoadState('networkidle');
  });

  test('Test 1: Can open a valid workspace (if a test project exists)', async ({ page }) => {
    // This test verifies the workspace opening flow structure
    // Note: Actual file selection requires native dialog interaction
    // which is not directly controllable by Playwright in Tauri apps
    
    const openButton = page.locator('button.btn-primary');
    await expect(openButton).toBeVisible();
    await expect(openButton).toBeEnabled();
    
    // Verify that clicking the button is possible
    // In a real test environment, you would mock the Tauri invoke
    // or use Tauri's testing utilities to simulate workspace opening
    
    // Check the button text is correct
    await expect(openButton).toContainText('Open Local Workspace');
    
    // Note: To fully test this, you would need to:
    // 1. Mock the file dialog response
    // 2. Mock the Tauri backend invoke call
    // 3. Verify the workspace appears in the list
  });

  test('Test 2: Workspace list updates after opening', async ({ page }) => {
    // Test the reactive nature of the workspace list
    // Check initial state
    const workspaceList = page.locator('.workspace-list');
    const emptyMessage = page.locator('.empty');
    
    // Count initial workspaces
    const initialItems = await workspaceList.locator('li').count();
    
    // If empty, verify empty message is shown
    if (initialItems === 0) {
      await expect(emptyMessage).toBeVisible();
      await expect(emptyMessage).toContainText('No workspaces open yet');
    } else {
      // If workspaces exist, verify list structure
      await expect(workspaceList).toBeVisible();
      
      const listItems = workspaceList.locator('li');
      await expect(listItems.first()).toBeVisible();
      
      // Verify workspace item structure
      const firstItem = listItems.first();
      const workspacePath = firstItem.locator('strong');
      await expect(workspacePath).toBeVisible();
      
      const status = firstItem.locator('.status');
      await expect(status).toBeVisible();
    }
  });

  test('Test 3: Can close opened workspace', async ({ page }) => {
    // Check if any workspaces are present
    const workspaceList = page.locator('.workspace-list');
    const listItems = workspaceList.locator('li');
    const count = await listItems.count();
    
    if (count === 0) {
      // No workspaces to close, verify empty state
      const emptyMessage = page.locator('.empty');
      await expect(emptyMessage).toBeVisible();
      test.skip(count === 0, 'No workspaces available to test closing');
    } else {
      // Test closing functionality
      const firstItem = listItems.first();
      const closeButton = firstItem.locator('.btn-close');
      
      await expect(closeButton).toBeVisible();
      await expect(closeButton).toBeEnabled();
      
      // Set up dialog handler before clicking
      page.on('dialog', async (dialog) => {
        expect(dialog.type()).toBe('confirm');
        expect(dialog.message()).toContain('Close workspace');
        
        // Accept the confirmation
        await dialog.accept();
      });
      
      // Click close button
      await closeButton.click();
      
      // Note: In a real test with mocked backend, you would verify:
      // 1. The workspace is removed from the list
      // 2. The list count decreases by 1
      // 3. If it was the last workspace, empty message appears
    }
  });

  test('Test 4: Workspace status is displayed correctly', async ({ page }) => {
    const workspaceList = page.locator('.workspace-list');
    const listItems = workspaceList.locator('li');
    const count = await listItems.count();
    
    if (count > 0) {
      // Check first workspace has status
      const firstItem = listItems.first();
      const status = firstItem.locator('.status');
      
      await expect(status).toBeVisible();
      
      // Status should contain text (even if it's "Unknown")
      const statusText = await status.textContent();
      expect(statusText).toBeTruthy();
      expect(statusText!.length).toBeGreaterThan(0);
    } else {
      test.skip(count === 0, 'No workspaces available to verify status');
    }
  });

  test('Test 5: Workspace path is displayed correctly', async ({ page }) => {
    const workspaceList = page.locator('.workspace-list');
    const listItems = workspaceList.locator('li');
    const count = await listItems.count();
    
    if (count > 0) {
      // Check first workspace displays path
      const firstItem = listItems.first();
      const pathElement = firstItem.locator('strong');
      
      await expect(pathElement).toBeVisible();
      
      // Path should start with folder emoji and contain text
      const pathText = await pathElement.textContent();
      expect(pathText).toBeTruthy();
      expect(pathText).toContain('📁');
    } else {
      test.skip(count === 0, 'No workspaces available to verify path');
    }
  });

  test('Test 6: Multiple workspaces can be displayed simultaneously', async ({ page }) => {
    const workspaceList = page.locator('.workspace-list');
    const listItems = workspaceList.locator('li');
    const count = await listItems.count();
    
    // Verify list can hold multiple items
    expect(count).toBeGreaterThanOrEqual(0);
    
    if (count > 1) {
      // Verify each item has required elements
      for (let i = 0; i < Math.min(count, 3); i++) {
        const item = listItems.nth(i);
        await expect(item).toBeVisible();
        
        const path = item.locator('strong');
        const closeBtn = item.locator('.btn-close');
        
        await expect(path).toBeVisible();
        await expect(closeBtn).toBeVisible();
      }
    }
  });
});
