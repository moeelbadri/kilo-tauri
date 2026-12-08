<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { open } from '@tauri-apps/plugin-dialog';
  import { onMount, onDestroy } from 'svelte';
  import { createKiloClient } from '@kilocode/sdk';

  // ---- Types ----------------------------------------------------------------
  type WorkspaceInfo = {
    id: string;
    path: string;
    port: number;
    password: string;
    status: string;
  };

  type KiloSession = {
    id: string;
    title?: string;
    slug?: string;
    directory?: string;
    summary?: { additions: number; deletions: number; files: number };
    model?: { id: string; providerID: string };
    time?: { created: number; updated?: number };
  };

  type ChatMessage = {
    id: string;
    role: 'user' | 'assistant';
    content: string;
    createdAt: number;
    toolCalls?: Array<{ id: string; tool: string; status: string; title?: string; output?: string }>;
    reasoning?: string;
    diffs?: Array<{ file: string; additions: number; deletions: number }>;
    error?: string;
  };

  // ---- State ----------------------------------------------------------------
  let workspaces: WorkspaceInfo[] = $state([]);
  let activeWorkspace: WorkspaceInfo | null = $state(null);
  let sessions: KiloSession[] = $state([]);
  let activeSession: KiloSession | null = $state(null);
  let chatMessages: ChatMessage[] = $state([]);
  let fileDiffs: Array<{ file: string; additions: number; deletions: number }> = $state([]);

  let input = $state('');
  let isLoading = $state(false);
  let error = $state('');
  let openingWorkspace = $state(false);

  let client: any = $state(null);
  let eventSource: any = $state(null);
  let messagesEl: HTMLElement | undefined = $state(undefined);

  // ---- Helpers --------------------------------------------------------------
  function formatPath(p: string) {
    const parts = p.replace(/\\/g, '/').split('/');
    return parts[parts.length - 1] || p;
  }

  function formatTime(ts: number) {
    if (!ts) return '';
    return new Date(ts).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
  }

  function formatStatus(status: any) {
    if (typeof status === 'string') return status;
    return Object.keys(status)[0] ?? 'unknown';
  }

  // ---- Workspace management -------------------------------------------------
  async function chooseWorkspace() {
    const selected = await open({ directory: true, multiple: false, title: 'Select Workspace Folder' });
    if (!selected) return;

    openingWorkspace = true;
    error = '';
    try {
      const result = await invoke<{ workspace_id: string; port: number }>('open_local_workspace', {
        request: { path: selected }
      });
      await refreshWorkspaces();
      // Auto-select newly opened workspace
      const ws = workspaces.find(w => w.id === result.workspace_id);
      if (ws) selectWorkspace(ws);
    } catch (e: any) {
      error = String(e);
    } finally {
      openingWorkspace = false;
    }
  }

  async function refreshWorkspaces() {
    try {
      const raw = await invoke<any[]>('list_workspaces');
      workspaces = raw.map(w => ({
        id: w.id?.['0'] ?? w.id ?? '',
        path: w.path ?? '',
        port: w.port ?? 0,
        password: w.password ?? '',
        status: formatStatus(w.status ?? 'unknown')
      }));
    } catch {}
  }

  async function closeWorkspace(ws: WorkspaceInfo) {
    if (activeWorkspace?.id === ws.id) {
      clearWorkspace();
    }
    try {
      await invoke('close_workspace', { workspaceId: ws.id });
      await refreshWorkspaces();
    } catch (e: any) {
      error = String(e);
    }
  }

  function clearWorkspace() {
    if (eventSource) {
      try { eventSource.close?.(); } catch {}
      eventSource = null;
    }
    activeWorkspace = null;
    activeSession = null;
    sessions = [];
    chatMessages = [];
    fileDiffs = [];
    client = null;
  }

  // ---- Workspace chat -------------------------------------------------------
  async function selectWorkspace(ws: WorkspaceInfo) {
    clearWorkspace();
    activeWorkspace = ws;

    try {
      client = createKiloClient({ baseUrl: `http://127.0.0.1:${ws.port}` });
      await loadSessions();
    } catch (e) {
      error = `Failed to connect: ${e}`;
    }
  }

  async function loadSessions() {
    if (!client) return;
    try {
      const r = await client.session.list();
      sessions = (r.data ?? []) as KiloSession[];
      if (sessions.length > 0) {
        await selectSession(sessions[0]);
      }
    } catch (e) {
      error = `Failed to load sessions: ${e}`;
    }
  }

  async function selectSession(session: KiloSession) {
    activeSession = session;
    chatMessages = [];
    fileDiffs = [];
    subscribeToEvents();
    await loadMessages(session.id);
    await loadDiffs(session.id);
  }

  async function newSession() {
    if (!client) return;
    try {
      const r = await client.session.create({});
      if (r.data?.id) {
        await loadSessions();
        const sess = sessions.find(s => s.id === r.data.id) ?? r.data;
        await selectSession(sess);
      }
    } catch (e) {
      error = `Failed to create session: ${e}`;
    }
  }

  async function loadMessages(sessionId: string) {
    if (!client) return;
    try {
      const r = await client.session.messages({ path: { sessionID: sessionId } });
      const msgs = r.data ?? [];
      chatMessages = msgs.map((m: any) => ({
        id: m.id,
        role: m.role,
        content: extractMessageText(m),
        createdAt: m.time?.created ?? Date.now(),
        error: m.error ? (m.error.data?.message ?? JSON.stringify(m.error)) : undefined
      }));
    } catch {}
  }

  async function loadDiffs(sessionId: string) {
    if (!client) return;
    try {
      const r = await client.session.diff({ path: { sessionID: sessionId } });
      fileDiffs = (r.data ?? []).map((d: any) => ({
        file: d.file,
        additions: d.additions ?? 0,
        deletions: d.deletions ?? 0
      }));
    } catch {}
  }

  function extractMessageText(msg: any): string {
    // Message content can come from parts or directly
    if (typeof msg.text === 'string') return msg.text;
    if (typeof msg.content === 'string') return msg.content;
    // Parts-based messages from the API (tool use, text, etc.)
    return msg.parts?.map((p: any) => p.text ?? '').filter(Boolean).join('\n') ?? '';
  }

  function subscribeToEvents() {
    if (!client || !activeSession) return;
    // Subscribe to SSE event stream for real-time updates
    client.event.subscribe({
      onSseEvent: (event: any) => {
        const data = event.data;
        if (!data) return;

        if (data.type === 'message.updated' && data.properties?.info) {
          const info = data.properties.info;
          if (info.sessionID !== activeSession?.id) return;
          const idx = chatMessages.findIndex(m => m.id === info.id);
          const msg: ChatMessage = {
            id: info.id,
            role: info.role,
            content: extractMessageText(info),
            createdAt: info.time?.created ?? Date.now(),
            error: info.error ? (info.error.data?.message ?? JSON.stringify(info.error)) : undefined
          };
          if (idx >= 0) {
            chatMessages[idx] = msg;
          } else {
            chatMessages.push(msg);
          }
        }

        if (data.type === 'message.part.updated' && data.properties?.part) {
          const part = data.properties.part;
          if (part.sessionID !== activeSession?.id) return;

          if (part.type === 'text') {
            // Live-update the assistant message text
            const idx = chatMessages.findIndex(m => m.id === part.messageID);
            if (idx >= 0) {
              chatMessages[idx] = { ...chatMessages[idx], content: part.text ?? '' };
            } else {
              chatMessages.push({
                id: part.messageID,
                role: 'assistant',
                content: part.text ?? '',
                createdAt: Date.now()
              });
            }
          }

          if (part.type === 'tool') {
            updateToolCall(part);
          }
        }

        if (data.type === 'session.updated') {
          loadDiffs(activeSession!.id);
        }
      }
    }).then((sse: any) => {
      eventSource = sse;
    }).catch(() => {});
  }

  function updateToolCall(part: any) {
    const idx = chatMessages.findIndex(m => m.id === part.messageID);
    if (idx < 0) return;

    const existing = chatMessages[idx].toolCalls ?? [];
    const tcIdx = existing.findIndex(tc => tc.id === part.id);
    const tc = {
      id: part.id,
      tool: part.tool,
      status: part.state?.status ?? 'pending',
      title: part.state?.title,
      output: part.state?.status === 'completed' ? part.state.output : undefined
    };
    if (tcIdx >= 0) {
      existing[tcIdx] = tc;
    } else {
      existing.push(tc);
    }
    chatMessages[idx] = { ...chatMessages[idx], toolCalls: [...existing] };
  }

  // ---- Sending messages -----------------------------------------------------
  async function send() {
    if (!input.trim() || !client || !activeSession || isLoading) return;
    const text = input.trim();
    input = '';
    isLoading = true;
    error = '';

    // Add user message immediately
    chatMessages.push({
      id: `user-${Date.now()}`,
      role: 'user',
      content: text,
      createdAt: Date.now()
    });
    scrollToBottom();

    try {
      await client.session.promptAsync({
        path: { sessionID: activeSession.id },
        body: { content: text }
      });
      // SSE events will update chatMessages in real time
      // But poll for final state after a moment
      pollMessages();
    } catch (e: any) {
      error = String(e);
      chatMessages.push({
        id: `error-${Date.now()}`,
        role: 'assistant',
        content: '',
        createdAt: Date.now(),
        error: String(e)
      });
    } finally {
      isLoading = false;
    }
  }

  let pollTimer: ReturnType<typeof setTimeout> | null = null;
  function pollMessages() {
    if (pollTimer) clearTimeout(pollTimer);
    pollTimer = setTimeout(async () => {
      if (activeSession) {
        await loadMessages(activeSession.id);
        await loadDiffs(activeSession.id);
        scrollToBottom();
      }
    }, 2000);
  }

  async function abortCurrent() {
    if (!activeSession || !client) return;
    try {
      await client.session.abort({ path: { sessionID: activeSession.id } });
    } catch {}
  }

  function scrollToBottom() {
    setTimeout(() => {
      if (messagesEl) messagesEl.scrollTop = messagesEl.scrollHeight;
    }, 50);
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === 'Enter' && !e.shiftKey) {
      e.preventDefault();
      send();
    }
  }

  // ---- Lifecycle ------------------------------------------------------------
  onMount(() => {
    refreshWorkspaces();
  });

  onDestroy(() => {
    if (eventSource) try { eventSource.close?.(); } catch {}
    if (pollTimer) clearTimeout(pollTimer);
  });
</script>

<!-- ============================================================ MARKUP -->
<div class="app">
  <!-- Sidebar -->
  <aside class="sidebar">
    <div class="sidebar-header">
      <span class="logo">⚡ Kilo</span>
      <button class="btn-add" onclick={chooseWorkspace} disabled={openingWorkspace} title="Open workspace">
        {openingWorkspace ? '…' : '+'}
      </button>
    </div>

    <!-- Workspace list -->
    <div class="sidebar-section">
      <div class="section-label">WORKSPACES</div>
      {#each workspaces as ws}
        <div
          class="workspace-item {activeWorkspace?.id === ws.id ? 'active' : ''}"
          role="button"
          tabindex="0"
          onclick={() => selectWorkspace(ws)}
          onkeydown={(e) => e.key === 'Enter' && selectWorkspace(ws)}
        >
          <span class="ws-icon">📁</span>
          <span class="ws-name" title={ws.path}>{formatPath(ws.path)}</span>
          <button class="ws-close" onclick={(e) => { e.stopPropagation(); closeWorkspace(ws); }} title="Close">✕</button>
        </div>
      {/each}

      {#if workspaces.length === 0 && !openingWorkspace}
        <div class="sidebar-empty">No workspaces open.<br>Click + to get started.</div>
      {/if}
    </div>

    <!-- Session list -->
    {#if activeWorkspace}
      <div class="sidebar-section">
        <div class="section-label sessions-header">
          <span>SESSIONS</span>
          <button class="btn-new-session" onclick={newSession} title="New session">+</button>
        </div>
        {#each sessions as sess}
          <div
            class="session-item {activeSession?.id === sess.id ? 'active' : ''}"
            role="button"
            tabindex="0"
            onclick={() => selectSession(sess)}
            onkeydown={(e) => e.key === 'Enter' && selectSession(sess)}
          >
            <span class="sess-icon">💬</span>
            <span class="sess-name" title={sess.id}>{sess.title ?? sess.slug ?? sess.id.slice(-8)}</span>
          </div>
        {/each}
        {#if sessions.length === 0}
          <div class="sidebar-empty">No sessions yet.</div>
        {/if}
      </div>
    {/if}
  </aside>

  <!-- Main area -->
  <div class="main">
    {#if !activeWorkspace}
      <!-- Welcome screen -->
      <div class="welcome">
        <div class="welcome-icon">⚡</div>
        <h1>Kilo Desktop</h1>
        <p>Open a workspace to start chatting with your AI coding agent.</p>
        <button class="btn-primary" onclick={chooseWorkspace} disabled={openingWorkspace}>
          {openingWorkspace ? 'Opening…' : 'Open Workspace'}
        </button>
        {#if error}
          <div class="error-box">{error}</div>
        {/if}
      </div>
    {:else}
      <!-- Chat area -->
      <div class="chat-area">
        <!-- Chat header -->
        <div class="chat-header">
          <div class="chat-header-left">
            <span class="breadcrumb-ws" title={activeWorkspace.path}>{formatPath(activeWorkspace.path)}</span>
            {#if activeSession}
              <span class="breadcrumb-sep">›</span>
              <span class="breadcrumb-sess">{activeSession.title ?? activeSession.slug ?? 'Session'}</span>
            {/if}
          </div>
          <div class="chat-header-right">
            {#if isLoading}
              <button class="btn-abort" onclick={abortCurrent}>⏹ Abort</button>
            {/if}
            <span class="port-badge">:{activeWorkspace.port}</span>
          </div>
        </div>

        <!-- Messages + side panel -->
        <div class="chat-body">
          <!-- Messages -->
          <div class="messages" bind:this={messagesEl}>
            {#if chatMessages.length === 0}
              <div class="chat-empty">
                <p>Ask Kilo to build, fix, or explain something.</p>
                <p class="chat-hint">Press Enter to send, Shift+Enter for a new line.</p>
              </div>
            {:else}
              {#each chatMessages as msg (msg.id)}
                <div class="msg-row {msg.role}">
                  <div class="msg-avatar">{msg.role === 'assistant' ? '⚡' : '👤'}</div>
                  <div class="msg-bubble">
                    <div class="msg-meta">
                      <span class="msg-role">{msg.role === 'assistant' ? 'Kilo' : 'You'}</span>
                      <span class="msg-time">{formatTime(msg.createdAt)}</span>
                    </div>

                    {#if msg.error}
                      <div class="msg-error">❌ {msg.error}</div>
                    {:else if msg.content}
                      <div class="msg-text">{msg.content}</div>
                    {:else if !msg.toolCalls?.length}
                      <div class="msg-loading">
                        <span class="dot-flashing"></span>
                      </div>
                    {/if}

                    {#if msg.toolCalls?.length}
                      <div class="tool-calls">
                        {#each msg.toolCalls as tc}
                          <div class="tool-call {tc.status}">
                            <span class="tool-icon">
                              {tc.status === 'completed' ? '✓' : tc.status === 'error' ? '✕' : '⟳'}
                            </span>
                            <span class="tool-name">{tc.title ?? tc.tool}</span>
                            {#if tc.output && tc.status === 'completed'}
                              <details class="tool-output">
                                <summary>Output</summary>
                                <pre>{tc.output}</pre>
                              </details>
                            {/if}
                          </div>
                        {/each}
                      </div>
                    {/if}
                  </div>
                </div>
              {/each}
            {/if}
          </div>

          <!-- Side panel -->
          <aside class="side-panel">
            <!-- File diffs -->
            <div class="panel-section">
              <div class="panel-label">FILES CHANGED</div>
              {#if fileDiffs.length === 0}
                <div class="panel-empty">No changes yet</div>
              {:else}
                <ul class="diff-list">
                  {#each fileDiffs as d}
                    <li class="diff-item">
                      <span class="diff-file" title={d.file}>{d.file.split('/').pop() ?? d.file}</span>
                      <span class="diff-stats">
                        <span class="add">+{d.additions}</span>
                        <span class="del">-{d.deletions}</span>
                      </span>
                    </li>
                  {/each}
                </ul>
              {/if}
            </div>

            <!-- Session info -->
            {#if activeSession?.summary}
              <div class="panel-section">
                <div class="panel-label">SESSION STATS</div>
                <div class="stat-row"><span>Files</span><span>{activeSession.summary.files}</span></div>
                <div class="stat-row"><span>+Lines</span><span class="add">{activeSession.summary.additions}</span></div>
                <div class="stat-row"><span>-Lines</span><span class="del">{activeSession.summary.deletions}</span></div>
              </div>
            {/if}

            <!-- Model -->
            {#if activeSession?.model}
              <div class="panel-section">
                <div class="panel-label">MODEL</div>
                <div class="model-info">{activeSession.model.id}</div>
              </div>
            {/if}
          </aside>
        </div>

        <!-- Input -->
        <div class="chat-input">
          {#if error}
            <div class="error-box">{error}</div>
          {/if}
          <div class="input-row">
            <textarea
              bind:value={input}
              onkeydown={handleKeydown}
              placeholder={activeSession ? 'Ask Kilo anything… (Enter to send)' : 'Select or create a session to start'}
              disabled={!activeSession || isLoading}
              rows="3"
            ></textarea>
            <button class="btn-send" onclick={send} disabled={!activeSession || isLoading || !input.trim()}>
              {isLoading ? '…' : '→'}
            </button>
          </div>
        </div>
      </div>
    {/if}
  </div>
</div>

<style>
  /* Reset */
  * { box-sizing: border-box; }

  .app {
    display: flex;
    height: 100vh;
    width: 100vw;
    background: #0d1117;
    color: #cdd9e5;
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', system-ui, sans-serif;
    font-size: 14px;
    overflow: hidden;
  }

  /* ---- Sidebar ---- */
  .sidebar {
    width: 220px;
    min-width: 220px;
    background: #161b22;
    border-right: 1px solid #30363d;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  .sidebar-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 14px 12px 12px;
    border-bottom: 1px solid #30363d;
  }

  .logo {
    font-weight: 700;
    font-size: 15px;
    color: #58a6ff;
  }

  .btn-add {
    width: 26px;
    height: 26px;
    border-radius: 6px;
    border: 1px solid #30363d;
    background: transparent;
    color: #58a6ff;
    font-size: 18px;
    line-height: 1;
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
    transition: background 0.15s;
  }

  .btn-add:hover:not(:disabled) { background: #21262d; }
  .btn-add:disabled { opacity: 0.4; cursor: not-allowed; }

  .sidebar-section {
    padding: 10px 0;
    border-bottom: 1px solid #30363d;
    overflow-y: auto;
    flex-shrink: 0;
    max-height: 50%;
  }

  .section-label {
    padding: 2px 12px 6px;
    font-size: 11px;
    font-weight: 600;
    color: #8b949e;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .sessions-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding-right: 8px;
  }

  .btn-new-session {
    width: 20px;
    height: 20px;
    border-radius: 4px;
    border: 1px solid #30363d;
    background: transparent;
    color: #58a6ff;
    font-size: 15px;
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .btn-new-session:hover { background: #21262d; }

  .workspace-item,
  .session-item {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 6px 12px;
    cursor: pointer;
    transition: background 0.1s;
    border-radius: 0;
    user-select: none;
  }

  .workspace-item:hover,
  .session-item:hover { background: #21262d; }

  .workspace-item.active,
  .session-item.active { background: #1f3a5f; color: #58a6ff; }

  .ws-icon, .sess-icon { flex-shrink: 0; font-size: 13px; }

  .ws-name, .sess-name {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 13px;
  }

  .ws-close {
    opacity: 0;
    padding: 2px 5px;
    border: none;
    background: transparent;
    color: #8b949e;
    font-size: 12px;
    cursor: pointer;
    border-radius: 3px;
    transition: opacity 0.15s, background 0.15s;
  }

  .workspace-item:hover .ws-close { opacity: 1; }
  .ws-close:hover { background: #ef4444; color: white; }

  .sidebar-empty {
    padding: 10px 12px;
    color: #484f58;
    font-size: 12px;
    line-height: 1.5;
  }

  /* ---- Main ---- */
  .main {
    flex: 1;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  /* Welcome */
  .welcome {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 1rem;
    text-align: center;
    padding: 2rem;
  }

  .welcome-icon { font-size: 3rem; }

  .welcome h1 {
    margin: 0;
    font-size: 2rem;
    font-weight: 700;
    color: #58a6ff;
  }

  .welcome p {
    margin: 0;
    color: #8b949e;
    max-width: 400px;
  }

  .btn-primary {
    padding: 0.6rem 1.5rem;
    background: #238636;
    border: 1px solid #2ea043;
    border-radius: 6px;
    color: white;
    font-size: 14px;
    cursor: pointer;
    transition: background 0.15s;
  }

  .btn-primary:hover:not(:disabled) { background: #2ea043; }
  .btn-primary:disabled { opacity: 0.5; cursor: not-allowed; }

  /* Chat area */
  .chat-area {
    flex: 1;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  .chat-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 10px 16px;
    background: #161b22;
    border-bottom: 1px solid #30363d;
    min-height: 48px;
  }

  .chat-header-left {
    display: flex;
    align-items: center;
    gap: 6px;
    overflow: hidden;
    flex: 1;
  }

  .breadcrumb-ws {
    font-weight: 600;
    color: #58a6ff;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .breadcrumb-sep { color: #484f58; }

  .breadcrumb-sess {
    color: #8b949e;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 13px;
  }

  .chat-header-right {
    display: flex;
    align-items: center;
    gap: 10px;
    flex-shrink: 0;
  }

  .port-badge {
    font-size: 11px;
    color: #484f58;
    background: #21262d;
    padding: 2px 6px;
    border-radius: 4px;
    border: 1px solid #30363d;
  }

  .btn-abort {
    padding: 4px 10px;
    background: #ef4444;
    border: none;
    border-radius: 5px;
    color: white;
    font-size: 12px;
    cursor: pointer;
    transition: background 0.15s;
  }

  .btn-abort:hover { background: #dc2626; }

  .chat-body {
    flex: 1;
    display: flex;
    overflow: hidden;
  }

  /* Messages */
  .messages {
    flex: 1;
    overflow-y: auto;
    padding: 16px;
    display: flex;
    flex-direction: column;
    gap: 16px;
    scroll-behavior: smooth;
  }

  .chat-empty {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    color: #484f58;
    text-align: center;
    gap: 6px;
  }

  .chat-hint { font-size: 12px; }

  .msg-row {
    display: flex;
    gap: 10px;
    max-width: 100%;
  }

  .msg-row.user { flex-direction: row-reverse; }

  .msg-avatar {
    width: 32px;
    height: 32px;
    border-radius: 8px;
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 15px;
    flex-shrink: 0;
    background: #21262d;
  }

  .msg-bubble {
    max-width: 75%;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .msg-row.user .msg-bubble { align-items: flex-end; }

  .msg-meta {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 12px;
    color: #8b949e;
  }

  .msg-role { font-weight: 600; color: #cdd9e5; }

  .msg-text {
    background: #21262d;
    border: 1px solid #30363d;
    border-radius: 10px;
    padding: 10px 14px;
    white-space: pre-wrap;
    line-height: 1.6;
    word-break: break-word;
  }

  .msg-row.user .msg-text {
    background: #1f3a5f;
    border-color: #2d5a9e;
  }

  .msg-error {
    background: rgba(239,68,68,0.1);
    border: 1px solid #ef4444;
    border-radius: 8px;
    padding: 8px 12px;
    color: #ef4444;
    font-size: 13px;
  }

  .msg-loading {
    padding: 10px 14px;
    background: #21262d;
    border: 1px solid #30363d;
    border-radius: 10px;
  }

  .dot-flashing {
    display: inline-block;
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: #58a6ff;
    animation: flash 1s infinite;
  }

  @keyframes flash {
    0%, 100% { opacity: 1; }
    50% { opacity: 0.2; }
  }

  /* Tool calls */
  .tool-calls {
    display: flex;
    flex-direction: column;
    gap: 4px;
    margin-top: 4px;
  }

  .tool-call {
    display: flex;
    align-items: flex-start;
    gap: 6px;
    background: #21262d;
    border: 1px solid #30363d;
    border-radius: 6px;
    padding: 6px 10px;
    font-size: 13px;
  }

  .tool-call.completed { border-color: #2ea043; }
  .tool-call.error { border-color: #ef4444; }

  .tool-icon { flex-shrink: 0; }
  .tool-name { flex: 1; color: #cdd9e5; }

  .tool-output {
    width: 100%;
    margin-top: 4px;
  }

  .tool-output summary {
    cursor: pointer;
    color: #8b949e;
    font-size: 12px;
  }

  .tool-output pre {
    margin: 4px 0 0;
    padding: 6px;
    background: #0d1117;
    border-radius: 4px;
    font-size: 12px;
    white-space: pre-wrap;
    word-break: break-all;
    max-height: 200px;
    overflow-y: auto;
    color: #cdd9e5;
    font-family: 'Cascadia Code', 'Consolas', monospace;
  }

  /* Side panel */
  .side-panel {
    width: 240px;
    min-width: 240px;
    border-left: 1px solid #30363d;
    background: #161b22;
    overflow-y: auto;
    padding: 10px 0;
    display: flex;
    flex-direction: column;
    gap: 0;
  }

  .panel-section {
    padding: 8px 12px;
    border-bottom: 1px solid #21262d;
  }

  .panel-label {
    font-size: 11px;
    font-weight: 600;
    color: #8b949e;
    text-transform: uppercase;
    letter-spacing: 0.5px;
    margin-bottom: 8px;
  }

  .panel-empty {
    color: #484f58;
    font-size: 12px;
  }

  .diff-list {
    list-style: none;
    padding: 0;
    margin: 0;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .diff-item {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
    font-size: 12px;
  }

  .diff-file {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: #cdd9e5;
  }

  .diff-stats {
    display: flex;
    gap: 4px;
    flex-shrink: 0;
  }

  .add { color: #3fb950; }
  .del { color: #f85149; }

  .stat-row {
    display: flex;
    justify-content: space-between;
    font-size: 12px;
    padding: 2px 0;
    color: #8b949e;
  }

  .model-info {
    font-size: 12px;
    color: #58a6ff;
    word-break: break-all;
  }

  /* Input */
  .chat-input {
    padding: 12px 16px;
    background: #161b22;
    border-top: 1px solid #30363d;
  }

  .input-row {
    display: flex;
    gap: 8px;
    align-items: flex-end;
  }

  textarea {
    flex: 1;
    background: #0d1117;
    border: 1px solid #30363d;
    border-radius: 8px;
    color: #cdd9e5;
    font-family: inherit;
    font-size: 14px;
    padding: 10px 12px;
    resize: none;
    outline: none;
    transition: border-color 0.15s;
    line-height: 1.5;
  }

  textarea:focus { border-color: #58a6ff; }
  textarea:disabled { opacity: 0.5; cursor: not-allowed; }

  .btn-send {
    width: 42px;
    height: 42px;
    border-radius: 8px;
    background: #238636;
    border: 1px solid #2ea043;
    color: white;
    font-size: 20px;
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
    transition: background 0.15s;
  }

  .btn-send:hover:not(:disabled) { background: #2ea043; }
  .btn-send:disabled { opacity: 0.4; cursor: not-allowed; }

  /* Error */
  .error-box {
    padding: 8px 12px;
    background: rgba(239,68,68,0.1);
    border: 1px solid #ef4444;
    border-radius: 6px;
    color: #ef4444;
    font-size: 13px;
    margin-bottom: 8px;
  }
</style>
