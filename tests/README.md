# Playwright Test Suite for Kilo Tauri

## Overview

Comprehensive E2E test suite for the Kilo Tauri desktop application using Playwright.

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

### Tauri-Specific Considerations

1. **File Dialogs**: Native file picker dialogs cannot be automated directly by Playwright. Tests verify UI structure but skip actual file selection. For full E2E testing, consider:
   - Mocking Tauri `invoke` calls
   - Using Tauri's test utilities
   - Manual testing workflows

2. **Confirm Dialogs**: The app uses native `confirm()` dialogs for workspace closing. Tests handle these with Playwright's dialog API.

3. **Backend Mocking**: For complete test coverage, mock Tauri backend commands:
   - `open_local_workspace`
   - `list_workspaces`
   - `close_workspace`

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

## CI Integration

Tests are configured for CI environments:
- Runs in headless mode
- 2 retries on failure
- Single worker (sequential execution)
- Automatic screenshots and videos on failure

## Future Enhancements

1. Add Tauri invoke mocking for complete E2E coverage
2. Add visual regression testing
3. Add accessibility (a11y) tests
4. Add performance benchmarks
5. Add cross-platform testing (Windows, macOS, Linux)
6. Add mobile viewport tests
7. Integrate with Tauri's native testing utilities

## Troubleshooting

### Tests timing out
- Increase timeout in `playwright.config.ts`
- Check if dev server is starting correctly
- Verify port 1420 is not in use

### Tests failing randomly
- Check for race conditions in async operations
- Add explicit waits for dynamic content
- Verify network conditions are stable

### File dialog tests skipped
- This is expected behavior
- Native dialogs require platform-specific automation
- Consider mocking for full coverage
