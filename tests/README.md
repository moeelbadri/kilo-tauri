# Playwright Test Suite for Kilo Tauri

## Overview

Comprehensive E2E test suite for the Kilo Tauri desktop application using Playwright with mocked Tauri APIs for browser-based testing.

## Test Files

### 1. `tests/e2e/main.spec.ts`
Tests core application functionality:
- Application launch and title verification
- Primary button presence and functionality
- Error handling display
- Workspace closing functionality
- Loading states
- Workspace list structure

### 2. `tests/e2e/workspace.spec.ts`
Tests workspace management:
- Opening valid workspaces
- Workspace list updates
- Closing workspaces
- Status display
- Path display
- Multiple workspace handling

### 3. `tests/e2e/ui-layout.spec.ts`
Tests UI layout and styling:
- Feature cards (Local Mode, Remote Servers, Secure Storage)
- Dark theme rendering
- Button states and interactions
- Header section
- Content layout structure
- Hover effects
- Responsive layout

## Tauri API Mocking

### setup.ts

The test suite includes a `tests/setup.ts` file that mocks Tauri APIs to prevent runtime errors when running tests in a browser environment (Playwright's Chromium).

**Mocked APIs:**
- `window.__TAURI_INTERNALS__.invoke` - Mocks Tauri backend commands
  - `get_workspaces` → Returns empty array `[]`
  - `open_workspace` → Returns mock workspace object
  - `close_workspace` → Returns `true`
- `window.__TAURI_INTERNALS__.dialog` - Mocks file/folder picker dialogs
  - `open()` → Returns `null` (user cancelled)
  - `save()` → Returns `null`
  - `message()`, `ask()`, `confirm()` → Return `false`

**Usage:**
Each test spec file imports `setupTauriMocks` and calls it in `test.beforeEach()`:

```typescript
import { setupTauriMocks } from '../setup';

test.beforeEach(async ({ page }) => {
  await page.addInitScript(setupTauriMocks);
  await page.goto('/');
});
```

### Why Mocking is Needed

1. **Import Errors**: The Svelte app imports Tauri APIs that are only available in the Tauri runtime
2. **Runtime Errors**: Without mocking, calls to `invoke()` or `open()` throw errors in browser tests
3. **UI Testing**: Mocking allows UI tests to run without actual Tauri backend interaction
4. **CI/CD**: Browser-based tests can run in standard CI environments without Tauri

### Limitations

**What Works:**
- UI rendering and structure tests
- Styling and layout verification
- Component visibility and state tests
- DOM manipulation verification

**What Doesn't Work (mocked):**
- Actual file picker dialogs (returns null)
- Real workspace operations (returns empty/mock data)
- Backend invoke calls (returns mock responses)
- Native OS integrations

## Configuration

### playwright.config.ts

- **Test Directory**: `./tests`
- **Output Directory**: `./test-results`
- **Timeout**: 30 seconds per test
- **Browsers**: Chromium (headless and headed modes)
- **Reporters**: list + HTML
- **Viewport**: 800x600 (matches app window)

### Projects

1. **chromium-headless**: Runs tests in headless mode (default for CI)
2. **chromium-headed**: Runs tests with visible browser (for debugging)

## Running Tests

### Run all tests (headless)
```bash
npm run test:e2e
```

### Run with UI mode (interactive)
```bash
npm run test:e2e:ui
```

### Run in headed mode (see browser)
```bash
npm run test:e2e:headed
```

### Run specific test file
```bash
npx playwright test tests/e2e/main.spec.ts
```

### Run specific test by name
```bash
npx playwright test -g "App launches and shows correct title"
```

### Run tests in a specific project
```bash
npx playwright test --project=chromium-headed
```

## Development Notes

### Test Strategy

The test suite uses a **UI-focused testing strategy** with mocked Tauri APIs:

1. **UI Structure**: Verify DOM elements, classes, and hierarchy
2. **Visual States**: Test loading states, empty states, error states
3. **User Interactions**: Test button clicks, dialog handling (mocked responses)
4. **Styling**: Verify CSS properties, theme colors, layout
5. **Responsiveness**: Test viewport sizing and element positioning

### Adding New Tests

When adding new tests:

1. Import `setupTauriMocks` from `../setup`
2. Call `await page.addInitScript(setupTauriMocks)` in `beforeEach`
3. Focus on UI/UX verification rather than backend functionality
4. Add comments explaining what's mocked vs. what's tested

### Test Environment

The test suite expects the app to run on `http://localhost:1420` (Vite dev server). The `webServer` configuration automatically starts the dev server if not running.

## Debugging

### View test report
```bash
npx playwright show-report test-results/html
```

### Debug specific test
```bash
npx playwright test --debug tests/e2e/main.spec.ts
```

### Generate trace
Traces are automatically generated on first retry. View with:
```bash
npx playwright show-trace test-results/.../trace.zip
```

### Check mock console logs
Mocked Tauri API calls log to the browser console:
```
[Mock] Tauri APIs mocked successfully
[Mock] Tauri invoke called: get_workspaces
[Mock] Tauri dialog.open called
```

## CI Integration

Tests are configured for CI environments:
- Runs in headless mode
- 2 retries on failure
- Single worker (sequential execution)
- Automatic screenshots and videos on failure
- No actual Tauri backend required (mocked)

## Future Enhancements

1. ✅ **Tauri API mocking** - Implemented for browser-based testing
2. Add visual regression testing
3. Add accessibility (a11y) tests
4. Add performance benchmarks
5. Add actual Tauri E2E tests (using Tauri's test utilities)
6. Add integration tests with real backend
7. Add mobile viewport tests

## Troubleshooting

### Tests timing out
- Increase timeout in `playwright.config.ts`
- Check if dev server is starting correctly
- Verify port 1420 is not in use

### Tests failing randomly
- Check for race conditions in async operations
- Add explicit waits for dynamic content
- Verify network conditions are stable

### Import errors for Tauri APIs
- Verify `setupTauriMocks` is called in `beforeEach`
- Check that `page.addInitScript()` runs before `page.goto()`
- Review browser console for mock initialization logs

### Mock not working
- Ensure setup.ts is imported correctly
- Verify the mock is called before navigation
- Check browser console for "[Mock]" logs
- Try running in headed mode to see console output
