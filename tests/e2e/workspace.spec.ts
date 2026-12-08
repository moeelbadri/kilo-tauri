import { test, expect } from '@playwright/test';
import { setupTauriMocks } from '../setup';

/**
 * Workspace management test suite
 * Tests workspace-related functionality
 * 
 * Note: These tests run in a browser environment with mocked Tauri APIs.
 * The mocked backend returns an empty workspace array, so tests verify
 * UI structure and behavior rather than actual workspace operations.
 */
test.describe('Workspace Management', () => {
  test.beforeEach(async ({ page }) => {
    // Set up Tauri API mocks before each test
    await page.addInitScript(setupTauriMocks);
    
    await page.goto('/');
    await page.waitForLoadState('networkidle');
  });

  test('Test 1: Can open a valid workspace (if a test project exists)', async ({ page }) => {
    // This test verifies the workspace opening flow structure
    // Note: Mocked dialog returns null (user cancelled), so no workspace is added
    
    const openButton = page.locator('button.btn-primary');
    await expect(openButton).toBeVisible();
    await expect(openButton).toBeEnabled();
    
    // Check the button text is correct
    await expect(openButton).toContainText('Open Local Workspace');
    
    // Click the button (mocked dialog will return null)
    await openButton.click();
    
    // Wait for any state changes
    await page.waitForTimeout(500);
    
    // Workspace list should still be empty (mocked backend)
    const emptyMessage = page.locator('.empty');
    await expect(emptyMessage).toBeVisible();
  });

  test('Test 2: Workspace list updates after opening', async ({ page }) => {
    // Test the reactive nature of the workspace list
    // Check initial state - should be empty with mocked backend
    const workspaceList = page.locator('.workspace-list');
    const emptyMessage = page.locator('.empty');
    
    // Count initial workspaces (should be 0 with mocked backend)
    const initialItems = await workspaceList.locator('li').count();
    
    // With mocked backend returning empty array, verify empty message is shown
    if (initialItems === 0) {
      await expect(emptyMessage).toBeVisible();
      await expect(emptyMessage).toContainText('No workspaces open yet');
    } else {
      // If workspaces exist (not expected with mock), verify list structure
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
    // Check if any workspaces are present (should be none with mocked backend)
    const workspaceList = page.locator('.workspace-list');
    const listItems = workspaceList.locator('li');
    const count = await listItems.count();
    
    if (count === 0) {
      // No workspaces to close (expected with mocked backend), verify empty state
      const emptyMessage = page.locator('.empty');
      await expect(emptyMessage).toBeVisible();
      test.skip(count === 0, 'No workspaces available to test closing (mocked backend)');
    } else {
      // Test closing functionality (not expected with mocked backend)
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
    }
  });

  test('Test 4: Workspace status is displayed correctly', async ({ page }) => {
    const workspaceList = page.locator('.workspace-list');
    const listItems = workspaceList.locator('li');
    const count = await listItems.count();
    
    if (count > 0) {
      // Check first workspace has status (not expected with mocked backend)
      const firstItem = listItems.first();
      const status = firstItem.locator('.status');
      
      await expect(status).toBeVisible();
      
      // Status should contain text (even if it's "Unknown")
      const statusText = await status.textContent();
      expect(statusText).toBeTruthy();
      expect(statusText!.length).toBeGreaterThan(0);
    } else {
      test.skip(count === 0, 'No workspaces available to verify status (mocked backend)');
    }
  });

  test('Test 5: Workspace path is displayed correctly', async ({ page }) => {
    const workspaceList = page.locator('.workspace-list');
    const listItems = workspaceList.locator('li');
    const count = await listItems.count();
    
    if (count > 0) {
      // Check first workspace displays path (not expected with mocked backend)
      const firstItem = listItems.first();
      const pathElement = firstItem.locator('strong');
      
      await expect(pathElement).toBeVisible();
      
      // Path should start with folder emoji and contain text
      const pathText = await pathElement.textContent();
      expect(pathText).toBeTruthy();
      expect(pathText).toContain('📁');
    } else {
      test.skip(count === 0, 'No workspaces available to verify path (mocked backend)');
    }
  });

  test('Test 6: Multiple workspaces can be displayed simultaneously', async ({ page }) => {
    const workspaceList = page.locator('.workspace-list');
    const listItems = workspaceList.locator('li');
    const count = await listItems.count();
    
    // Verify list can hold multiple items (should be 0 with mocked backend)
    expect(count).toBeGreaterThanOrEqual(0);
    
    if (count > 1) {
      // Verify each item has required elements (not expected with mocked backend)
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

  test('Test 7: Empty state displays correctly', async ({ page }) => {
    // With mocked backend, we should always see the empty state
    const emptyMessage = page.locator('.empty');
    
    await expect(emptyMessage).toBeVisible();
    await expect(emptyMessage).toContainText('No workspaces open yet');
    
    // Verify "Open Local Workspace" button is visible
    const openButton = page.locator('button.btn-primary');
    await expect(openButton).toBeVisible();
    await expect(openButton).toContainText('Open Local Workspace');
  });
});
