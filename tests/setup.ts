/**
 * Global test setup for mocking Tauri APIs
 * 
 * This setup runs before all tests to mock Tauri APIs that would
 * normally only be available in the Tauri runtime environment.
 * 
 * When running tests in a browser (Playwright's chromium), the Tauri
 * bridge is not available, so we need to mock these APIs to prevent
 * runtime errors during import and execution.
 */

/**
 * Mock the Tauri core invoke API
 * 
 * This is used by the Svelte app to communicate with the Rust backend.
 * In the test environment, we return empty objects/null to allow the
 * UI tests to run without actual backend interaction.
 */
export function mockTauriInvoke() {
  // @ts-ignore - Adding global mock for Tauri
  window.__TAURI_INTERNALS__ = {
    invoke: async (cmd: string, args?: any) => {
      console.log(`[Mock] Tauri invoke called: ${cmd}`, args);
      
      // Mock responses for different commands
      switch (cmd) {
        case 'get_workspaces':
          return [];
        case 'open_workspace':
          return { path: args?.path || '/mock/path', status: 'running' };
        case 'close_workspace':
          return true;
        default:
          return {};
      }
    }
  };
  
  // Also mock the @tauri-apps/api/core module
  if (typeof window !== 'undefined') {
    // @ts-ignore
    window.__TAURI__ = window.__TAURI_INTERNALS__;
  }
}

/**
 * Mock the Tauri dialog plugin
 * 
 * The dialog plugin is used to show native file/folder pickers.
 * In tests, we return null (user cancelled) to allow tests to continue
 * without blocking on native dialogs.
 */
export function mockTauriDialog() {
  // @ts-ignore - Adding global mock for Tauri dialog
  if (!window.__TAURI_INTERNALS__) {
    window.__TAURI_INTERNALS__ = {};
  }
  
  // @ts-ignore
  window.__TAURI_INTERNALS__.dialog = {
    open: async (options?: any) => {
      console.log('[Mock] Tauri dialog.open called', options);
      // Return null to simulate user cancelling the dialog
      return null;
    },
    save: async (options?: any) => {
      console.log('[Mock] Tauri dialog.save called', options);
      return null;
    },
    message: async (message: string, options?: any) => {
      console.log('[Mock] Tauri dialog.message called', message, options);
    },
    ask: async (message: string, options?: any) => {
      console.log('[Mock] Tauri dialog.ask called', message, options);
      return false;
    },
    confirm: async (message: string, options?: any) => {
      console.log('[Mock] Tauri dialog.confirm called', message, options);
      return false;
    }
  };
}

/**
 * Mock all Tauri APIs needed for testing
 * 
 * Call this function in test.beforeAll() or test.beforeEach()
 * to set up all necessary mocks before the app loads.
 */
export function setupTauriMocks() {
  mockTauriInvoke();
  mockTauriDialog();
  
  console.log('[Mock] Tauri APIs mocked successfully');
}
