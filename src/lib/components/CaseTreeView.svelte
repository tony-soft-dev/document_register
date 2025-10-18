<script lang="ts">
    import type { Case } from "../types";

    export let currentCase: Case | null = null;
    export let selectedFilePath: string | null = null;
    export let onFileSelect: (filePath: string, index: number) => void;

    let expanded = true;

    function toggleExpand() {
        expanded = !expanded;
    }

    function handleFileClick(filePath: string, index: number) {
        onFileSelect(filePath, index);
    }

    function getFileName(path: string): string {
        return path.split("\\").pop() || path.split("/").pop() || path;
    }

    function getRelativePath(fullPath: string, basePath: string): string {
        return fullPath
            .replace(basePath + "\\", "")
            .replace(basePath + "/", "");
    }
</script>

{#if currentCase}
    <div class="tree-view">
        <div class="tree-header">
            <h3>Case Structure</h3>
        </div>

        <!-- Root Folder -->
        <div class="tree-node root">
            <button class="folder-toggle" onclick={toggleExpand}>
                <span class="icon">{expanded ? "📂" : "📁"}</span>
                <span class="folder-name">{currentCase.folderName}</span>
            </button>
        </div>

        {#if expanded}
            <!-- To be processed folder -->
            <div class="tree-node subfolder">
                <div class="folder-label">
                    <span class="icon">📂</span>
                    <span class="folder-name highlight"
                        >Docs to be processed</span
                    >
                    <span class="file-count"
                        >({currentCase.filesToProcess.length} files)</span
                    >
                </div>

                <!-- Files in To be processed -->
                <div class="files-container">
                    {#each currentCase.filesToProcess as file, index}
                        <button
                            class="file-item {selectedFilePath === file.path
                                ? 'selected'
                                : ''} {file.form.saved ? 'saved' : ''}"
                            onclick={() => handleFileClick(file.path, index)}
                        >
                            <span class="file-icon">📄</span>
                            <span class="file-name">{file.name}</span>
                            {#if file.form.saved}
                                <span class="saved-badge">✓</span>
                            {/if}
                        </button>
                    {/each}
                </div>
            </div>

            <!-- PDF folder (destination) -->
            <div class="tree-node subfolder">
                <div class="folder-label">
                    <span class="icon">📁</span>
                    <span class="folder-name muted">PDF</span>
                    <span class="folder-desc">(Destination folder)</span>
                </div>
            </div>

            <!-- Excel file -->
            {#if currentCase.excelFilePath}
                <div class="tree-node file">
                    <span class="file-icon">📊</span>
                    <span class="file-name muted"
                        >{getFileName(currentCase.excelFilePath)}</span
                    >
                    <span class="folder-desc">(Metadata log)</span>
                </div>
            {/if}
        {/if}
    </div>
{:else}
    <div class="tree-view empty">
        <p>No case loaded. Click "Scan Cases" to begin.</p>
    </div>
{/if}

<style>
    .tree-view {
        background: white;
        height: 100%;
        overflow-y: auto;
        padding: 1rem;
        border-right: 1px solid #ddd;
    }

    .tree-view.empty {
        display: flex;
        align-items: center;
        justify-content: center;
        color: #999;
        font-size: 0.875rem;
    }

    .tree-header {
        margin-bottom: 1rem;
        padding-bottom: 0.5rem;
        border-bottom: 2px solid #0078d4;
    }

    .tree-header h3 {
        margin: 0;
        font-size: 1rem;
        font-weight: 600;
        color: #333;
    }

    .tree-node {
        margin: 0.25rem 0;
    }

    .tree-node.root {
        margin-bottom: 0.5rem;
    }

    .tree-node.subfolder {
        margin-left: 1.5rem;
        margin-bottom: 0.75rem;
    }

    .tree-node.file {
        margin-left: 1.5rem;
        padding: 0.5rem;
        display: flex;
        align-items: center;
        gap: 0.5rem;
        font-size: 0.875rem;
    }

    .folder-toggle {
        background: none;
        border: none;
        padding: 0.5rem;
        cursor: pointer;
        display: flex;
        align-items: center;
        gap: 0.5rem;
        font-size: 0.875rem;
        font-weight: 600;
        color: #333;
        width: 100%;
        text-align: left;
        transition: background 0.2s;
        border-radius: 4px;
    }

    .folder-toggle:hover {
        background: #f5f5f5;
    }

    .folder-label {
        padding: 0.5rem;
        display: flex;
        align-items: center;
        gap: 0.5rem;
        font-size: 0.875rem;
        font-weight: 500;
        color: #333;
        border-radius: 4px;
    }

    .folder-name {
        font-weight: 500;
    }

    .folder-name.highlight {
        color: #0078d4;
        font-weight: 600;
    }

    .folder-name.muted {
        color: #666;
        font-weight: 400;
    }

    .file-count {
        color: #666;
        font-size: 0.75rem;
        font-weight: 400;
    }

    .folder-desc {
        color: #999;
        font-size: 0.75rem;
        font-weight: 400;
        font-style: italic;
    }

    .icon {
        font-size: 1rem;
    }

    .files-container {
        margin-left: 1.5rem;
        margin-top: 0.25rem;
    }

    .file-item {
        display: flex;
        align-items: center;
        gap: 0.5rem;
        padding: 0.5rem 0.75rem;
        margin: 2px 0;
        border: 1px solid transparent;
        border-radius: 4px;
        background: white;
        cursor: pointer;
        font-size: 0.875rem;
        transition: all 0.2s;
        width: 100%;
        text-align: left;
    }

    .file-item:hover {
        background: #f5f5f5;
        border-color: #ddd;
    }

    .file-item.selected {
        background: #e6f3ff;
        border-color: #0078d4;
        color: #0078d4;
        font-weight: 500;
    }

    .file-item.saved {
        background: #f0f9f0;
    }

    .file-item.saved.selected {
        background: #d4edda;
        border-color: #28a745;
    }

    .file-icon {
        font-size: 1rem;
    }

    .file-name {
        flex: 1;
        overflow: hidden;
        text-overflow: ellipsis;
        white-space: nowrap;
    }

    .saved-badge {
        color: #28a745;
        font-weight: 700;
        font-size: 1rem;
    }
</style>
