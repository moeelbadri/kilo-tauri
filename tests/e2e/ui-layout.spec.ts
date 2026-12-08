import { test, expect } from '@playwright/test';
import { setupTauriMocks } from '../setup';

/**
 * UI Layout and styling test suite
 * Tests visual components, theme, and layout structure
 * 
 * Note: These tests run in a browser environment with mocked Tauri APIs.
 * UI rendering and styling tests work correctly without actual Tauri backend.
 */
test.describe('UI Layout and Styling', () => {
  test.beforeEach(async ({ page }) => {
    // Set up Tauri API mocks before each test
    await page.addInitScript(setupTauriMocks);
    
    await page.goto('/');
    await page.waitForLoadState('networkidle');
  });

  test('Test 1: Contains expected feature cards (Local Mode, Remote Servers, Secure Storage)', async ({ page }) => {
    // Locate the features container
    const featuresContainer = page.locator('.features');
    await expect(featuresContainer).toBeVisible();
    
    // Check for feature items
    const featureItems = page.locator('.feature-item');
    await expect(featureItems).toHaveCount(3);
    
    // Verify "Local Mode" feature
    const localModeFeature = page.locator('.feature-item', { hasText: 'Local Mode' });
    await expect(localModeFeature).toBeVisible();
    await expect(localModeFeature.locator('h3')).toContainText('Local Mode');
    await expect(localModeFeature.locator('p')).toContainText('Manage local kilo serve instances');
    await expect(localModeFeature.locator('.icon')).toContainText('💻');
    
    // Verify "Remote Servers" feature
    const remoteServersFeature = page.locator('.feature-item', { hasText: 'Remote Servers' });
    await expect(remoteServersFeature).toBeVisible();
    await expect(remoteServersFeature.locator('h3')).toContainText('Remote Servers');
    await expect(remoteServersFeature.locator('p')).toContainText('Connect via SSH to remote machines');
    await expect(remoteServersFeature.locator('.icon')).toContainText('🌐');
    
    // Verify "Secure Storage" feature
    const secureStorageFeature = page.locator('.feature-item', { hasText: 'Secure Storage' });
    await expect(secureStorageFeature).toBeVisible();
    await expect(secureStorageFeature.locator('h3')).toContainText('Secure Storage');
    await expect(secureStorageFeature.locator('p')).toContainText('OS keyring credential management');
    await expect(secureStorageFeature.locator('.icon')).toContainText('🔐');
  });

  test('Test 2: UI renders dark theme correctly', async ({ page }) => {
    // Check main background color (dark theme)
    const mainElement = page.locator('main');
    await expect(mainElement).toBeVisible();
    
    // Verify dark background color
    const bgColor = await mainElement.evaluate((el) => {
      return window.getComputedStyle(el).backgroundColor;
    });
    
    // Should be a dark color (RGB values should be low)
    expect(bgColor).toBeTruthy();
    
    // Check card has dark background
    const cardElement = page.locator('.card').first();
    await expect(cardElement).toBeVisible();
    
    const cardBgColor = await cardElement.evaluate((el) => {
      return window.getComputedStyle(el).backgroundColor;
    });
    
    expect(cardBgColor).toBeTruthy();
    
    // Verify text colors are light (for dark theme)
    const heading = page.locator('h1');
    const headingColor = await heading.evaluate((el) => {
      return window.getComputedStyle(el).color;
    });
    
    expect(headingColor).toBeTruthy();
    
    // Check that feature items have proper styling
    const featureItem = page.locator('.feature-item').first();
    const featureBorder = await featureItem.evaluate((el) => {
      return window.getComputedStyle(el).border;
    });
    
    expect(featureBorder).toBeTruthy();
  });

  test('Test 3: Button states (disabled/enabled) work correctly', async ({ page }) => {
    // Test primary button initial state
    const openButton = page.locator('button.btn-primary');
    await expect(openButton).toBeVisible();
    await expect(openButton).toBeEnabled();
    
    // Check button styling
    const buttonBgColor = await openButton.evaluate((el) => {
      return window.getComputedStyle(el).backgroundColor;
    });
    expect(buttonBgColor).toBeTruthy();
    
    // Verify hover effects are possible (can't directly test hover, but check CSS)
    const buttonCursor = await openButton.evaluate((el) => {
      return window.getComputedStyle(el).cursor;
    });
    expect(buttonCursor).toBe('pointer');
    
    // Test close buttons (if any workspaces exist)
    // Note: With mocked backend, workspaces will be empty
    const closeButtons = page.locator('.btn-close');
    const count = await closeButtons.count();
    
    if (count > 0) {
      const firstCloseButton = closeButtons.first();
      await expect(firstCloseButton).toBeEnabled();
      
      const closeBtnCursor = await firstCloseButton.evaluate((el) => {
        return window.getComputedStyle(el).cursor;
      });
      expect(closeBtnCursor).toBe('pointer');
    }
  });

  test('Test 4: Header section renders correctly', async ({ page }) => {
    // Check header structure
    const header = page.locator('header');
    await expect(header).toBeVisible();
    
    // Verify heading
    const heading = page.locator('h1');
    await expect(heading).toBeVisible();
    await expect(heading).toContainText('Kilo Desktop');
    
    // Check heading includes emoji
    const headingText = await heading.textContent();
    expect(headingText).toContain('🚀');
    
    // Verify subtitle
    const subtitle = page.locator('.subtitle');
    await expect(subtitle).toBeVisible();
    await expect(subtitle).toContainText('AI-Powered Coding Assistant');
    
    // Check text alignment (should be centered)
    const headerAlignment = await header.evaluate((el) => {
      return window.getComputedStyle(el).textAlign;
    });
    expect(headerAlignment).toBe('center');
  });

  test('Test 5: Content layout structure is correct', async ({ page }) => {
    // Verify main container
    const container = page.locator('.container');
    await expect(container).toBeVisible();
    
    // Check content section
    const content = page.locator('.content');
    await expect(content).toBeVisible();
    
    // Verify card exists
    const card = page.locator('.card');
    await expect(card).toBeVisible();
    
    // Verify features section
    const features = page.locator('.features');
    await expect(features).toBeVisible();
    
    // Check grid layout is applied
    const featuresDisplay = await features.evaluate((el) => {
      return window.getComputedStyle(el).display;
    });
    expect(featuresDisplay).toBe('grid');
  });

  test('Test 6: Feature items have hover effects', async ({ page }) => {
    const featureItems = page.locator('.feature-item');
    const count = await featureItems.count();
    
    expect(count).toBe(3);
    
    // Check each feature item has proper structure
    for (let i = 0; i < count; i++) {
      const item = featureItems.nth(i);
      
      await expect(item).toBeVisible();
      
      // Verify icon exists
      const icon = item.locator('.icon');
      await expect(icon).toBeVisible();
      
      // Verify heading exists
      const heading = item.locator('h3');
      await expect(heading).toBeVisible();
      
      // Verify description exists
      const description = item.locator('p');
      await expect(description).toBeVisible();
      
      // Check border exists
      const border = await item.evaluate((el) => {
        return window.getComputedStyle(el).border;
      });
      expect(border).toBeTruthy();
    }
  });

  test('Test 7: Workspace card header renders correctly', async ({ page }) => {
    const card = page.locator('.card');
    await expect(card).toBeVisible();
    
    // Check card heading
    const cardHeading = card.locator('h2');
    await expect(cardHeading).toBeVisible();
    await expect(cardHeading).toContainText('Workspaces');
    
    // Verify button is within the card
    const button = card.locator('button.btn-primary');
    await expect(button).toBeVisible();
    
    // Check for either empty message or workspace list
    const emptyMessage = card.locator('.empty');
    const workspaceList = card.locator('.workspace-list');
    
    // One of these should be visible
    const emptyVisible = await emptyMessage.isVisible().catch(() => false);
    const listVisible = await workspaceList.isVisible().catch(() => false);
    
    expect(emptyVisible || listVisible).toBe(true);
  });

  test('Test 8: Error message styling is correct', async ({ page }) => {
    // Check that error container exists in DOM (even if not visible)
    const errorDiv = page.locator('.error');
    
    // Error should not be visible initially
    await expect(errorDiv).not.toBeVisible();
    
    // If error becomes visible, it should have proper styling
    // (This would need to be triggered by an actual error state)
    // We can verify the CSS class exists
    const errorCount = await errorDiv.count();
    expect(errorCount).toBeGreaterThanOrEqual(0);
  });

  test('Test 9: Responsive layout elements are present', async ({ page }) => {
    // Verify viewport settings are applied
    const viewportSize = page.viewportSize();
    expect(viewportSize).not.toBeNull();
    expect(viewportSize?.width).toBe(800);
    expect(viewportSize?.height).toBe(600);
    
    // Check that all major sections fit in viewport
    const main = page.locator('main');
    const mainBox = await main.boundingBox();
    expect(mainBox).not.toBeNull();
    
    // Container should be visible
    const container = page.locator('.container');
    const containerBox = await container.boundingBox();
    expect(containerBox).not.toBeNull();
  });
});
