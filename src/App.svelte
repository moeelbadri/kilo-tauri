<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { open } from '@tauri-apps/plugin-dialog';
  import { onMount } from 'svelte';
  
  let workspaces: any[] = $state([]);
  let loading: boolean = $state(false);
  let error: string = $state('');

  async function openWorkspace() {
    // Open Windows file picker for folder selection
    const selected = await open({
      directory: true,
      multiple: false,
      title: 'Select Workspace Folder'
    });
    
    if (!selected) return; // User cancelled
    
    loading = true;
    error = '';
    
    try {
      const result = await invoke('open_local_workspace', {
        request: { path: selected }
      });
      console.log('Workspace opened:', result);
      await loadWorkspaces();
    } catch (err) {
      error = `Failed to open workspace: ${err}`;
      console.error(err);
    } finally {
      loading = false;
    }
  }

  async function loadWorkspaces() {
    try {
      workspaces = await invoke('list_workspaces') as any[];
    } catch (err) {
      console.error('Failed to load workspaces:', err);
    }
  }

  async function closeWorkspace(id: string, path: string) {
    if (!confirm(`Close workspace "${path}"?`)) {
      return;
    }
    
    error = '';
    try {
      await invoke('close_workspace', { workspaceId: id });
      await loadWorkspaces();
    } catch (err) {
      error = `Failed to close workspace: ${err}`;
      console.error(err);
    }
  }

  function handleCloseWorkspace(workspace: any) {
    return () => closeWorkspace(workspace.id as string, workspace.path);
  }

  function formatStatus(status: any): string {
    if (typeof status === 'string') return status;
    if (typeof status === 'object' && status !== null) {
      return Object.keys(status)[0] || 'Unknown';
    }
    return 'Unknown';
  }

  onMount(() => {
    loadWorkspaces();
  });
</script>

<main>
  <div class="container">
    <header>
      <h1>🚀 Kilo Desktop</h1>
      <p class="subtitle">AI-Powered Coding Assistant</p>
    </header>

    <div class="content">
      <div class="card">
        <h2>Workspaces</h2>
        
        <button class="btn-primary" onclick={openWorkspace} disabled={loading}>
          {loading ? '⏳ Opening...' : '+ Open Local Workspace'}
        </button>

        {#if error}
          <div class="error">{error}</div>
        {/if}

        {#if workspaces.length === 0}
          <p class="empty">No workspaces open yet. Click the button above to get started!</p>
        {:else}
          <ul class="workspace-list">
            {#each workspaces as workspace}
              <li>
                <div class="workspace-header">
                  <div>
                    <strong>📁 {workspace.path}</strong>
                    <span class="status">{formatStatus(workspace.status)}</span>
                  </div>
                  <button 
                    class="btn-close" 
                    onclick={handleCloseWorkspace(workspace)}
                    title="Close workspace"
                  >
                    ✕
                  </button>
                </div>
              </li>
            {/each}
          </ul>
        {/if}
      </div>

      <div class="features">
        <div class="feature-item">
          <div class="icon">💻</div>
          <h3>Local Mode</h3>
          <p>Manage local kilo serve instances</p>
        </div>
        <div class="feature-item">
          <div class="icon">🌐</div>
          <h3>Remote Servers</h3>
          <p>Connect via SSH to remote machines</p>
        </div>
        <div class="feature-item">
          <div class="icon">🔐</div>
          <h3>Secure Storage</h3>
          <p>OS keyring credential management</p>
        </div>
      </div>
    </div>
  </div>
</main>

<style>
  main {
    width: 100%;
    min-height: 100vh;
    background: #0F172A;
  }

  .container {
    max-width: 1200px;
    margin: 0 auto;
    padding: 2rem;
  }

  header {
    text-align: center;
    margin-bottom: 3rem;
  }

  h1 {
    font-size: 3rem;
    font-weight: 700;
    margin: 0 0 0.5rem;
    color: #38BDF8;
  }

  .subtitle {
    font-size: 1.25rem;
    color: #CBD5E1;
    margin: 0;
  }

  .content {
    display: grid;
    gap: 2rem;
  }

  .card {
    background: #1E293B;
    border: 1px solid #334155;
    border-radius: 12px;
    padding: 2rem;
  }

  .card h2 {
    margin: 0 0 1.5rem;
    font-size: 1.5rem;
    color: #F8FAFC;
  }

  .btn-primary {
    width: 100%;
    padding: 1rem 2rem;
    background: #38BDF8;
    color: white;
    border: none;
    border-radius: 8px;
    font-size: 1rem;
    font-weight: 600;
    cursor: pointer;
    transition: all 0.2s;
  }

  .btn-primary:hover:not(:disabled) {
    background: #22D3EE;
    transform: translateY(-1px);
    box-shadow: 0 4px 12px rgba(56, 189, 248, 0.3);
  }

  .btn-primary:disabled {
    opacity: 0.6;
    cursor: not-allowed;
  }

  .error {
    margin-top: 1rem;
    padding: 1rem;
    background: rgba(239, 68, 68, 0.1);
    border: 1px solid #EF4444;
    border-radius: 8px;
    color: #EF4444;
  }

  .empty {
    margin-top: 1.5rem;
    text-align: center;
    color: #64748B;
    font-size: 0.95rem;
  }

  .workspace-list {
    list-style: none;
    padding: 0;
    margin: 1.5rem 0 0;
  }

  .workspace-list li {
    padding: 1rem;
    margin-bottom: 0.75rem;
    background: #0B0E14;
    border: 1px solid #334155;
    border-radius: 8px;
    transition: all 0.2s;
  }

  .workspace-list li:hover {
    border-color: #38BDF8;
    transform: translateX(4px);
  }

  .workspace-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 1rem;
  }

  .workspace-header > div {
    flex: 1;
  }

  .workspace-list strong {
    display: block;
    font-size: 1rem;
    color: #F8FAFC;
    margin-bottom: 0.5rem;
  }

  .status {
    display: inline-block;
    font-size: 0.85rem;
    color: #94A3B8;
  }

  .btn-close {
    padding: 0.5rem 0.75rem;
    background: #EF4444;
    color: white;
    border: none;
    border-radius: 6px;
    font-size: 1rem;
    font-weight: 600;
    cursor: pointer;
    transition: all 0.2s;
    flex-shrink: 0;
  }

  .btn-close:hover {
    background: #DC2626;
    transform: scale(1.05);
  }

  .features {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(250px, 1fr));
    gap: 1.5rem;
  }

  .feature-item {
    text-align: center;
    padding: 1.5rem;
    background: #1E293B;
    border: 1px solid #334155;
    border-radius: 12px;
    transition: all 0.2s;
  }

  .feature-item:hover {
    border-color: #38BDF8;
    transform: translateY(-2px);
  }

  .icon {
    font-size: 2.5rem;
    margin-bottom: 0.75rem;
  }

  .feature-item h3 {
    margin: 0 0 0.5rem;
    font-size: 1.1rem;
    color: #F8FAFC;
  }

  .feature-item p {
    margin: 0;
    font-size: 0.9rem;
    color: #64748B;
  }
</style>
