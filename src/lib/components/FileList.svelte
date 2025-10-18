<script lang="ts">
  import type { ToProcess } from '../types';

  export let files: ToProcess[] = [];
  export let selectedIndex: number = -1;
  export let onSelect: (index: number) => void;

  function handleSelect(index: number) {
    onSelect(index);
  }
</script>

<div class="file-list">
  <h3>Files to Process</h3>
  <div class="list-container">
    {#if files.length === 0}
      <p class="empty-message">No files to process</p>
    {:else}
      {#each files as file, index}
        <button
          class="file-item {selectedIndex === index ? 'selected' : ''} {file.form.saved ? 'saved' : ''}"
          on:click={() => handleSelect(index)}
        >
          <span class="file-name">{file.name}</span>
          {#if file.form.saved}
            <span class="status-badge">✓</span>
          {/if}
        </button>
      {/each}
    {/if}
  </div>
</div>

<style>
  .file-list {
    display: flex;
    flex-direction: column;
    height: 100%;
    background: #f5f5f5;
    border-right: 1px solid #ddd;
  }

  h3 {
    margin: 0;
    padding: 1rem;
    background: #fff;
    border-bottom: 1px solid #ddd;
    font-size: 1rem;
    font-weight: 600;
  }

  .list-container {
    flex: 1;
    overflow-y: auto;
    padding: 0.5rem;
  }

  .empty-message {
    text-align: center;
    color: #999;
    padding: 2rem 1rem;
    margin: 0;
  }

  .file-item {
    width: 100%;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0.75rem 1rem;
    margin-bottom: 0.5rem;
    background: white;
    border: 1px solid #ddd;
    border-radius: 4px;
    cursor: pointer;
    text-align: left;
    transition: all 0.2s;
  }

  .file-item:hover {
    background: #f9f9f9;
    border-color: #0078d4;
  }

  .file-item.selected {
    background: #0078d4;
    color: white;
    border-color: #0078d4;
  }

  .file-item.saved {
    border-left: 4px solid #10893e;
  }

  .file-name {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .status-badge {
    margin-left: 0.5rem;
    color: #10893e;
    font-weight: bold;
  }

  .file-item.selected .status-badge {
    color: white;
  }
</style>
