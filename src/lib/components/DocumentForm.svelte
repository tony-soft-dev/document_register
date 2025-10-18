<script lang="ts">
  import type { Form, DocType } from '../types';

  export let form: Form | null = null;
  export let disabled: boolean = true;
  export let onSave: () => void;

  const docTypes: DocType[] = [
    "Misc.",
    "Discovery",
    "General Correspondence",
    "Internal Forms",
    "Pleadings",
    "Evidence"
  ];

  function handleSave() {
    if (form) {
      form.saved = true;
      onSave();
    }
  }
</script>

<div class="document-form">
  <h3>Document Information</h3>

  {#if disabled || !form}
    <p class="disabled-message">Select a file to edit its information</p>
  {:else}
    <form on:submit|preventDefault={handleSave}>
      <div class="form-group">
        <label for="description">Description</label>
        <input
          id="description"
          type="text"
          bind:value={form.description}
          placeholder="Enter description"
          required
        />
      </div>

      <div class="form-group">
        <label for="date">Date</label>
        <input
          id="date"
          type="date"
          bind:value={form.date}
          required
        />
      </div>

      <div class="form-row">
        <div class="form-group">
          <label for="to">To</label>
          <input
            id="to"
            type="text"
            bind:value={form.to}
            placeholder="Recipient"
          />
        </div>

        <div class="form-group">
          <label for="from">From</label>
          <input
            id="from"
            type="text"
            bind:value={form.from}
            placeholder="Sender"
          />
        </div>
      </div>

      <div class="form-group">
        <label for="docType">Document Type</label>
        <select id="docType" bind:value={form.docType}>
          {#each docTypes as type}
            <option value={type}>{type}</option>
          {/each}
        </select>
      </div>

      <div class="form-group checkbox-group">
        <label>
          <input
            type="checkbox"
            bind:checked={form.privileged}
          />
          <span>Privileged</span>
        </label>
      </div>

      <button type="submit" class="save-btn">
        {form.saved ? 'Saved ✓' : 'Save Form'}
      </button>
    </form>
  {/if}
</div>

<style>
  .document-form {
    padding: 1rem;
    background: white;
    border-bottom: 1px solid #ddd;
  }

  h3 {
    margin: 0 0 1rem 0;
    font-size: 1rem;
    font-weight: 600;
  }

  .disabled-message {
    text-align: center;
    color: #999;
    padding: 2rem 1rem;
    margin: 0;
  }

  form {
    display: flex;
    flex-direction: column;
    gap: 1rem;
  }

  .form-group {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
  }

  .form-row {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 1rem;
  }

  label {
    font-size: 0.875rem;
    font-weight: 500;
    color: #333;
  }

  input[type="text"],
  input[type="date"],
  select {
    padding: 0.5rem;
    border: 1px solid #ddd;
    border-radius: 4px;
    font-size: 0.875rem;
  }

  input[type="text"]:focus,
  input[type="date"]:focus,
  select:focus {
    outline: none;
    border-color: #0078d4;
  }

  .checkbox-group label {
    flex-direction: row;
    align-items: center;
    gap: 0.5rem;
    cursor: pointer;
  }

  input[type="checkbox"] {
    width: 1.25rem;
    height: 1.25rem;
    cursor: pointer;
  }

  .save-btn {
    padding: 0.75rem 1.5rem;
    background: #0078d4;
    color: white;
    border: none;
    border-radius: 4px;
    font-size: 0.875rem;
    font-weight: 600;
    cursor: pointer;
    transition: background 0.2s;
  }

  .save-btn:hover {
    background: #106ebe;
  }

  .save-btn:active {
    background: #005a9e;
  }
</style>
