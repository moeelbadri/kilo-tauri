<script lang="ts">
  // Chat component for a single workspace session
  import { createKiloClient } from '@kilocode/sdk';
  import { onMount } from 'svelte';
  
  let { workspace, onBack }: {
    workspace: { id: string; path: string; port: number; password?: string };
    onBack: () => void;
  } = $props();
  
  let messages: Array<{ role: 'user' | 'assistant'; content: string; type?: 'text' | 'reasoning' }> = $state([]);
  let input: string = $state('');
  let isLoading: boolean = $state(false);
  let selectedSession: string | null = $state(null);
  let sessions: Array<{ id: string; title?: string }> = $state([]);
  let fileDiffs: Array<{ file: string; additions: number; deletions: number }> = $state([]);
  let terminalOutput: string = $state('');
  
  let client: any = $state(null);
  
  onMount(async () => {
    try {
      // Create Kilo client connected to this workspace's kilo serve
      client = await createKiloClient({
        baseUrl: `http://127.0.0.1:${workspace.port}`
      });
      
      // Get list of sessions
      const sessionsData = await client.session.list();
      if (sessionsData.data && sessionsData.data.length > 0) {
        selectedSession = sessionsData.data[0].id;
      }
      
      // Get file diffs if available
      const diffData = await client.session.diff();
      if (diffData.data) {
        fileDiffs = diffData.data;
      }
    } catch (err) {
      console.error('Failed to initialize chat:', err);
    }
  });
  
  async function loadMessages() {
    if (!selectedSession || !client) return;
    
    try {
      const data = await client.session.messages({ sessionID: selectedSession });
      if (data.data) {
        messages = data.data.map((msg: any) => ({
          role: msg.role,
          content: msg.content || msg.text || '',
          type: msg.type
        }));
      }
    } catch (err) {
      console.error('Failed to load messages:', err);
    }
  }
  
  async function sendMessage() {
    if (!input.trim() || !selectedSession || !client || isLoading) return;
    
    const message = input.trim();
    input = '';
    isLoading = true;
    
    try {
      // Add user message locally first
      messages.push({ role: 'user', content: message });
      
      // Send to Kilo
      const data = await client.session.prompt({
        sessionID: selectedSession,
        message: message
      });
      
      console.log('Prompt response:', data);
      
      // Reload messages to get the assistant's response
      await loadMessages();
      
      // Reload file diffs
      const diffData = await client.session.diff();
      if (diffData.data) {
        fileDiffs = diffData.data;
      }
    } catch (err) {
      console.error('Failed to send message:', err);
      messages.push({ role: 'assistant', content: `Error: ${err}` });
    } finally {
      isLoading = false;
    }
  }
  
  async function createNewSession() {
    if (!client) return;
    
    try {
      const data = await client.session.create({
        message: 'Start a new session'
      });
      
      if (data.data?.id) {
        selectedSession = data.data.id;
        await loadMessages();
        fileDiffs = [];
        terminalOutput = '';
      }
    } catch (err) {
      console.error('Failed to create session:', err);
    }
  }
  
  async function abortSession() {
    if (!selectedSession || !client) return;
    
    try {
      await client.session.abort({ sessionID: selectedSession });
    } catch (err) {
      console.error('Failed to abort session:', err);
    }
  }
  
  // Re-load messages when session changes
  $effect(() => {
    if (selectedSession) {
      loadMessages();
    }
  });
  
  function formatTime(timestamp: number) {
    return new Date(timestamp).toLocaleTimeString();
  }
  
  function isAssistant(msg: any) {
    return msg.role === 'assistant';
  }
</script>

<div class="chat-container">
  <div class="chat-header">
    <button class="btn-back" on:click={onBack}>← Back</button>
    <span class="workspace-path">{workspace.path}</span>
    <button class="btn-new-session" on:click={createNewSession}>+ New Session</button>
  </div>
  
  <div class="chat-main">
    <!-- Messages Panel -->
    <div class="messages-panel">
      {#if messages.length === 0}
        <div class="empty-chat">
          <p>Start a conversation with Kilo AI</p>
          <p>Ask it to build, fix, or explain code</p>
        </div>
      {:else}
        <div class="message-list">
          {#each messages as msg (msg.content)}
            <div class={`message-row ${isAssistant(msg) ? 'assistant' : 'user'}`}>
              <div class="message-avatar">
                {isAssistant(msg) ? '🤖' : '👤'}
              </div>
              <div class="message-content">
                <div class="message-meta">
                  <span class="role">{isAssistant(msg) ? 'Kilo' : 'You'}</span>
                   <span class="time">{formatTime(Date.now())}</span>
                </div>
                <div class="message-text">{msg.content}</div>
                
                {#if msg.type === 'reasoning'}
                  <div class="reasoning-block">
                    <details>
                      <summary>Reasoning</summary>
                      <div class="reasoning-text">{msg.content}</div>
                    </details>
                  </div>
                {/if}
              </div>
            </div>
          {/each}
        </div>
      {/if}
    </div>
    
    <!-- Side Panel (File Diffs & Terminal) -->
    <div class="side-panel">
      <div class="side-section">
        <h3>📁 Files Changed</h3>
        {#if fileDiffs.length === 0}
          <p class="empty-text">No file changes yet</p>
        {:else}
          <ul class="file-list">
            {#each fileDiffs as diff}
              <li class="file-item">
                <span class="file-path">{diff.file}</span>
                <span class="file-changes">{diff.additions} additions, {diff.deletions} deletions</span>
              </li>
            {/each}
          </ul>
        {/if}
      </div>
      
      <div class="side-section">
        <h3>💻 Terminal</h3>
        {#if terminalOutput}
          <pre class="terminal-output">{terminalOutput}</pre>
        {:else}
          <p class="empty-text">No terminal output yet</p>
        {/if}
      </div>
      
      {#if selectedSession}
        <div class="action-buttons">
          <button class="btn-secondary" on:click={abortSession} disabled={isLoading}>
            {isLoading ? '...' : 'Abort'}
          </button>
        </div>
      {/if}
    </div>
  </div>
  
  <!-- Input Area -->
  <div class="chat-input-area">
    <div class="input-container">
      <textarea
        bind:value={input}
        placeholder="Type your message..."
        on:keydown={(e) => {
          if (e.key === 'Enter' && !e.shiftKey) {
            e.preventDefault();
            sendMessage();
          }
        }}
        disabled={isLoading}
        rows="2"
      />
      <button class="btn-send" on:click={sendMessage} disabled={isLoading || !input.trim()}>
        {isLoading ? '...' : 'Send'}
      </button>
    </div>
  </div>
</div>

<style>
  .chat-container {
    display: flex;
    flex-direction: column;
    height: 100vh;
    background: #0F172A;
    color: #E2E8F0;
  }
  
  .chat-header {
    display: flex;
    align-items: center;
    gap: 1rem;
    padding: 0.75rem 1.5rem;
    background: #1E293B;
    border-bottom: 1px solid #334155;
    min-height: 60px;
  }
  
  .btn-back {
    padding: 0.5rem 1rem;
    background: #475569;
    color: white;
    border: none;
    border-radius: 6px;
    cursor: pointer;
    font-size: 0.9rem;
    transition: background 0.2s;
  }
  
  .btn-back:hover {
    background: #64748B;
  }
  
  .workspace-path {
    flex: 1;
    font-size: 0.9rem;
    color: #94A3B8;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  
  .btn-new-session {
    padding: 0.5rem 1rem;
    background: #38BDF8;
    color: white;
    border: none;
    border-radius: 6px;
    cursor: pointer;
    font-size: 0.9rem;
    transition: background 0.2s;
  }
  
  .btn-new-session:hover {
    background: #22D3EE;
  }
  
  .chat-main {
    flex: 1;
    display: flex;
    overflow: hidden;
  }
  
  .messages-panel {
    flex: 1;
    overflow-y: auto;
    padding: 1rem;
    background: #0F172A;
  }
  
  .empty-chat {
    text-align: center;
    padding: 4rem 2rem;
    color: #64748B;
  }
  
  .empty-chat p {
    margin: 0.5rem 0;
  }
  
  .message-list {
    display: flex;
    flex-direction: column;
    gap: 1rem;
    padding-bottom: 1rem;
  }
  
  .message-row {
    display: flex;
    gap: 1rem;
    max-width: 100%;
  }
  
  .message-row.user {
    flex-direction: row-reverse;
  }
  
  .message-avatar {
    width: 36px;
    height: 36px;
    border-radius: 6px;
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 1.2rem;
    flex-shrink: 0;
  }
  
  .message-row.assistant .message-avatar {
    background: #38BDF8;
  }
  
  .message-row.user .message-avatar {
    background: #6366F1;
  }
  
  .message-content {
    flex: 1;
    max-width: 80%;
  }
  
  .message-row.user .message-content {
    align-self: flex-end;
  }
  
  .message-meta {
    display: flex;
    gap: 0.75rem;
    margin-bottom: 0.25rem;
    font-size: 0.8rem;
    color: #94A3B8;
  }
  
  .role {
    font-weight: 600;
    color: #E2E8F0;
  }
  
  .message-text {
    background: #1E293B;
    padding: 0.75rem 1rem;
    border-radius: 12px;
    white-space: pre-wrap;
    line-height: 1.5;
  }
  
  .message-row.user .message-text {
    background: #6366F1;
    color: white;
    border-bottom-right-radius: 2px;
  }
  
  .message-row.assistant .message-text {
    background: #334155;
    border-bottom-left-radius: 2px;
  }
  
  .reasoning-block {
    margin-top: 0.5rem;
  }
  
  .reasoning-block details {
    background: #0F172A;
    border-radius: 6px;
    padding: 0.5rem;
  }
  
  .reasoning-block summary {
    cursor: pointer;
    color: #94A3B8;
    font-size: 0.8rem;
  }
  
  .reasoning-text {
    margin-top: 0.5rem;
    font-family: 'Consolas', 'Monaco', monospace;
    font-size: 0.85rem;
    color: #CBD5E1;
    white-space: pre-wrap;
  }
  
  .side-panel {
    width: 300px;
    background: #162032;
    border-left: 1px solid #334155;
    padding: 1rem;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 1rem;
  }
  
  .side-section {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }
  
  .side-section h3 {
    font-size: 0.9rem;
    color: #94A3B8;
    margin: 0 0 0.5rem;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }
  
  .empty-text {
    color: #64748B;
    font-size: 0.85rem;
    font-style: italic;
  }
  
  .file-list {
    list-style: none;
    padding: 0;
    margin: 0;
  }
  
  .file-item {
    display: flex;
    justify-content: space-between;
    padding: 0.5rem;
    background: #0F172A;
    border-radius: 6px;
    font-size: 0.85rem;
  }
  
  .file-path {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: #38BDF8;
  }
  
  .file-changes {
    color: #94A3B8;
    font-size: 0.75rem;
  }
  
  .terminal-output {
    background: #000;
    padding: 0.5rem;
    border-radius: 6px;
    font-family: 'Consolas', 'Monaco', monospace;
    font-size: 0.8rem;
    color: #E2E8F0;
    white-space: pre-wrap;
    max-height: 200px;
    overflow: auto;
  }
  
  .action-buttons {
    margin-top: auto;
    display: flex;
    gap: 0.5rem;
  }
  
  .btn-secondary {
    flex: 1;
    padding: 0.5rem 1rem;
    background: #EF4444;
    color: white;
    border: none;
    border-radius: 6px;
    cursor: pointer;
    font-size: 0.9rem;
    transition: background 0.2s;
  }
  
  .btn-secondary:hover:not(:disabled) {
    background: #DC2626;
  }
  
  .btn-secondary:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }
  
  .chat-input-area {
    padding: 1rem;
    background: #1E293B;
    border-top: 1px solid #334155;
  }
  
  .input-container {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }
  
  textarea {
    width: 100%;
    padding: 0.75rem 1rem;
    background: #0F172A;
    border: 1px solid #334155;
    border-radius: 8px;
    color: #E2E8F0;
    font-family: inherit;
    font-size: 1rem;
    resize: none;
    outline: none;
    transition: border-color 0.2s;
  }
  
  textarea:focus {
    border-color: #38BDF8;
  }
  
  textarea:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }
  
  .btn-send {
    padding: 0.75rem 1.5rem;
    background: #38BDF8;
    color: white;
    border: none;
    border-radius: 8px;
    cursor: pointer;
    font-size: 1rem;
    font-weight: 600;
    transition: all 0.2s;
    align-self: flex-end;
  }
  
  .btn-send:hover:not(:disabled) {
    background: #22D3EE;
    transform: translateY(-1px);
  }
  
  .btn-send:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }
</style>
