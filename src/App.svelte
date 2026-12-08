<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  
  let greetMsg = $state('');
  let name = $state('');
  
  async function greet() {
    greetMsg = await invoke<string>('greet', { name });
  }
</script>

<main>
  <div class="container">
    <h1>Welcome to Kilo</h1>
    
    <div class="row">
      <input bind:value={name} placeholder="Enter your name..." />
      <button onclick={greet}>Greet</button>
    </div>
    
    {#if greetMsg}
      <p>{greetMsg}</p>
    {/if}
  </div>
</main>

<style>
  .container {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    min-height: 100vh;
    padding: 2rem;
  }
  
  h1 {
    font-size: 3rem;
    font-weight: 700;
    margin-bottom: 2rem;
  }
  
  .row {
    display: flex;
    gap: 1rem;
    margin-bottom: 1rem;
  }
  
  input {
    padding: 0.5rem 1rem;
    border: 1px solid #ccc;
    border-radius: 4px;
    font-size: 1rem;
  }
  
  button {
    padding: 0.5rem 1.5rem;
    background-color: #38BDF8;
    color: white;
    border: none;
    border-radius: 4px;
    font-size: 1rem;
    cursor: pointer;
  }
  
  button:hover {
    background-color: #22D3EE;
  }
  
  p {
    font-size: 1.25rem;
    color: #666;
  }
</style>
