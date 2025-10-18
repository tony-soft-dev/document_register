<script lang="ts">
    import { onMount, tick } from "svelte";
    import { invoke } from "@tauri-apps/api/core";
    import FileList from "./lib/components/FileList.svelte";
    import DocumentForm from "./lib/components/DocumentForm.svelte";
    import FilePreview from "./lib/components/FilePreview.svelte";
    import Settings from "./lib/components/Settings.svelte";
    import {
        cases,
        currentCaseIndex,
        selectedFileIndex,
        employeeFolderPath,
        isScanning,
    } from "./lib/stores";
    import type { Case, ScanResult, ToProcess, SaveResult } from "./lib/types";

    let currentView: "main" | "settings" = "main";
    let errorMessages: string[] = [];
    let debugLogs: string[] = [];

    function addDebugLog(message: string) {
        debugLogs = [
            ...debugLogs,
            `[${new Date().toLocaleTimeString()}] ${message}`,
        ];
        if (debugLogs.length > 20) {
            debugLogs = debugLogs.slice(-20); // Keep only last 20 logs
        }
    }

    onMount(() => {
        const savedPath = localStorage.getItem("employeeFolderPath");
        if (savedPath) {
            employeeFolderPath.set(savedPath);
        }
        addDebugLog("App initialized");
        addDebugLog(
            `Cases: ${$cases.length}, CurrentIndex: ${$currentCaseIndex}`,
        );
    });

    // Reactive statements using $ syntax for better reactivity
    $: currentCase =
        $currentCaseIndex >= 0 && $currentCaseIndex < $cases.length
            ? $cases[$currentCaseIndex]
            : null;

    $: canNavigate = $cases.length > 0;

    // Compute selectedFile based on currentCase and selectedFileIndex
    // This ensures it updates when either dependency changes
    $: selectedFile = (() => {
        addDebugLog(
            `Computing selectedFile: caseIdx=${$currentCaseIndex}, fileIdx=${$selectedFileIndex}, case=${currentCase?.folderName}`,
        );

        if (!currentCase) {
            addDebugLog("  → null (no currentCase)");
            return null;
        }
        if ($selectedFileIndex < 0) {
            addDebugLog("  → null (selectedIndex < 0)");
            return null;
        }
        if ($selectedFileIndex >= currentCase.filesToProcess.length) {
            addDebugLog(
                `  → null (idx ${$selectedFileIndex} >= count ${currentCase.filesToProcess.length})`,
            );
            return null;
        }
        const file = currentCase.filesToProcess[$selectedFileIndex];
        addDebugLog(`  → ${file?.name} from ${currentCase.folderName}`);
        return file;
    })();

    async function handleScan() {
        if (!$employeeFolderPath) {
            alert("Please set the employee folder path in Settings first");
            return;
        }

        isScanning.set(true);
        errorMessages = [];

        try {
            const result: ScanResult = await invoke("scan_cases", {
                employeeFolderPath: $employeeFolderPath,
            });

            cases.set(result.cases);
            currentCaseIndex.set(result.cases.length > 0 ? 0 : -1);
            selectedFileIndex.set(
                result.cases.length > 0 &&
                    result.cases[0].filesToProcess.length > 0
                    ? 0
                    : -1,
            );

            if (result.errors.length > 0) {
                errorMessages = result.errors;
            }

            if (result.cases.length === 0) {
                alert("No cases with files to process were found");
            }
        } catch (error) {
            alert(`Error scanning: ${error}`);
        } finally {
            isScanning.set(false);
        }
    }

    function handlePrevious() {
        addDebugLog(
            `PREV clicked: curIdx=${$currentCaseIndex}, totalCases=${$cases.length}`,
        );
        if ($currentCaseIndex > 0 && $cases.length > 0) {
            const newIndex = $currentCaseIndex - 1;
            const prevCase = $cases[newIndex];
            if (!prevCase) {
                addDebugLog(`ERROR: prevCase undefined at index ${newIndex}`);
                return;
            }

            const newSelectedIndex =
                prevCase.filesToProcess?.length > 0 ? 0 : -1;
            addDebugLog(
                `PREV: ${$currentCaseIndex}→${newIndex}, fileIdx→${newSelectedIndex}`,
            );

            currentCaseIndex.set(newIndex);
            selectedFileIndex.set(newSelectedIndex);
        }
    }

    function handleNext() {
        addDebugLog(
            `NEXT clicked: curIdx=${$currentCaseIndex}, totalCases=${$cases.length}`,
        );
        if ($currentCaseIndex < $cases.length - 1 && $cases.length > 0) {
            const newIndex = $currentCaseIndex + 1;
            const nextCase = $cases[newIndex];
            if (!nextCase) {
                addDebugLog(`ERROR: nextCase undefined at index ${newIndex}`);
                return;
            }

            const newSelectedIndex =
                nextCase.filesToProcess?.length > 0 ? 0 : -1;
            addDebugLog(
                `NEXT: ${$currentCaseIndex}→${newIndex}, fileIdx→${newSelectedIndex}`,
            );

            currentCaseIndex.set(newIndex);
            selectedFileIndex.set(newSelectedIndex);
        }
    }

    function handleFileSelect(index: number) {
        selectedFileIndex.set(index);
    }

    function handleFormSave() {
        // Update the cases store to trigger reactivity
        cases.set([...$cases]);
    }

    async function handleSaveAll() {
        if (!currentCase) {
            return;
        }
        const hasUnsaved = currentCase.filesToProcess.some((f) => f.form.saved);

        if (!hasUnsaved) {
            alert("No forms have been saved yet");
            return;
        }

        if (!confirm("Save all marked documents and move files?")) {
            return;
        }

        try {
            const result = await invoke<SaveResult>("save_changes", {
                caseData: currentCase,
            });

            if (result.success) {
                alert("Files processed successfully!");
                // Rescan to update the list
                await handleScan();
            } else {
                const errorMsg = result.errors
                    .map((e) => `${e.fileName}: ${e.error}`)
                    .join("\n");
                alert(`Some files failed to process:\n${errorMsg}`);
            }
        } catch (error) {
            alert(`Error saving: ${error}`);
        }
    }
</script>

<div class="app">
    <header>
        <h1>Document Register [DEBUG MODE - v1.0]</h1>
        <nav>
            <button
                class="nav-btn {currentView === 'main' ? 'active' : ''}"
                on:click={() => (currentView = "main")}
            >
                Main
            </button>
            <button
                class="nav-btn {currentView === 'settings' ? 'active' : ''}"
                on:click={() => (currentView = "settings")}
            >
                Settings
            </button>
        </nav>
    </header>

    {#if currentView === "settings"}
        <Settings />
    {:else}
        <div
            style="background: yellow; color: black; padding: 8px; font-weight: bold; text-align: center; border-bottom: 2px solid orange;"
        >
            🔍 DEBUG: Logs={debugLogs.length} | SelectedFile={selectedFile?.name ||
                "NONE"} | FileIdx={$selectedFileIndex} | CaseIdx={$currentCaseIndex}
        </div>

        <div class="toolbar">
            <button
                on:click={handleScan}
                disabled={$isScanning || !$employeeFolderPath}
            >
                {$isScanning ? "Scanning..." : "Scan Cases"}
            </button>

            {#if canNavigate}
                <div class="navigation">
                    <button
                        on:click={handlePrevious}
                        disabled={$currentCaseIndex === 0}
                    >
                        Previous
                    </button>
                    <span class="case-info">
                        Case {$currentCaseIndex + 1} of {$cases.length}
                        {#if currentCase}
                            - {currentCase.folderName}
                        {/if}
                        <br />
                        <small style="color: #999;">
                            [DEBUG] selectedIndex: {$selectedFileIndex} | selectedFile:
                            {selectedFile?.name || "none"} | from case: {selectedFile
                                ? currentCase?.folderName
                                : "N/A"}
                        </small>
                    </span>
                    <button
                        on:click={handleNext}
                        disabled={$currentCaseIndex === $cases.length - 1}
                    >
                        Next
                    </button>
                </div>

                <button on:click={handleSaveAll} class="save-all-btn">
                    Save All
                </button>
            {/if}
        </div>

        {#if errorMessages.length > 0}
            <div class="error-banner">
                <h3>Warnings:</h3>
                <ul>
                    {#each errorMessages as error}
                        <li>{error}</li>
                    {/each}
                </ul>
            </div>
        {/if}

        <main class="content">
            {#if currentCase}
                {#key $currentCaseIndex}
                    <div class="left-panel">
                        <FileList
                            files={currentCase.filesToProcess}
                            selectedIndex={$selectedFileIndex}
                            onSelect={handleFileSelect}
                        />
                    </div>

                    <div class="middle-panel">
                        <DocumentForm
                            form={selectedFile?.form || null}
                            disabled={$selectedFileIndex === -1}
                            onSave={handleFormSave}
                        />
                        <FilePreview
                            filePath={selectedFile?.path || null}
                            fileName={selectedFile?.name || ""}
                        />
                    </div>
                {/key}
            {:else}
                <div class="empty-state">
                    <h2>No Cases Loaded</h2>
                    <p>
                        Click "Scan Cases" to begin or configure the employee
                        folder path in Settings.
                    </p>
                </div>
            {/if}
        </main>
    {/if}

    <!-- Debug Panel - Always visible -->
    <div class="debug-panel">
        <div
            style="display: flex; justify-content: space-between; align-items: center; padding: 0.5rem 1rem; background: #252525; border-bottom: 1px solid #333;"
        >
            <h4 style="margin: 0; color: #aed581; font-size: 0.875rem;">
                Debug Log (Total: {debugLogs.length})
            </h4>
            <button
                on:click={() => addDebugLog("Test log entry")}
                style="padding: 4px 12px; background: #0078d4; color: white; border: none; border-radius: 3px; cursor: pointer; font-size: 0.75rem;"
            >
                Test Log
            </button>
        </div>
        <div class="debug-log">
            {#if debugLogs.length === 0}
                <div class="debug-entry" style="color: #999;">
                    No logs yet... Click "Test Log" to verify logging works
                </div>
            {:else}
                {#each debugLogs as log}
                    <div class="debug-entry">{log}</div>
                {/each}
            {/if}
        </div>
    </div>
</div>

<style>
    :global(body) {
        margin: 0;
        padding: 0;
        font-family:
            -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Oxygen,
            Ubuntu, Cantarell, sans-serif;
        background: #f5f5f5;
    }

    .app {
        display: flex;
        flex-direction: column;
        height: 100vh;
        overflow: hidden;
        padding-bottom: 200px; /* Make room for debug panel */
    }

    header {
        background: #0078d4;
        color: white;
        padding: 1rem 2rem;
        display: flex;
        align-items: center;
        justify-content: space-between;
        box-shadow: 0 2px 4px rgba(0, 0, 0, 0.1);
    }

    h1 {
        margin: 0;
        font-size: 1.5rem;
        font-weight: 600;
    }

    nav {
        display: flex;
        gap: 0.5rem;
    }

    .nav-btn {
        padding: 0.5rem 1.5rem;
        background: transparent;
        color: white;
        border: 1px solid rgba(255, 255, 255, 0.5);
        border-radius: 4px;
        cursor: pointer;
        font-size: 0.875rem;
        transition: all 0.2s;
    }

    .nav-btn:hover {
        background: rgba(255, 255, 255, 0.1);
        border-color: white;
    }

    .nav-btn.active {
        background: white;
        color: #0078d4;
        border-color: white;
    }

    .toolbar {
        background: white;
        padding: 1rem 2rem;
        border-bottom: 1px solid #ddd;
        display: flex;
        gap: 1rem;
        align-items: center;
        flex-wrap: wrap;
    }

    .toolbar button {
        padding: 0.5rem 1.5rem;
        background: #0078d4;
        color: white;
        border: none;
        border-radius: 4px;
        cursor: pointer;
        font-size: 0.875rem;
        font-weight: 600;
        transition: background 0.2s;
    }

    .toolbar button:hover:not(:disabled) {
        background: #106ebe;
    }

    .toolbar button:disabled {
        opacity: 0.5;
        cursor: not-allowed;
    }

    .navigation {
        flex: 1;
        display: flex;
        align-items: center;
        gap: 1rem;
    }

    .case-info {
        font-size: 0.875rem;
        color: #666;
        white-space: nowrap;
    }

    .save-all-btn {
        background: #10893e !important;
    }

    .save-all-btn:hover:not(:disabled) {
        background: #0d6e33 !important;
    }

    .error-banner {
        background: #fff4ce;
        border: 1px solid #ffd83d;
        border-left: 4px solid #ffd83d;
        padding: 1rem 2rem;
        margin: 0;
    }

    .error-banner h3 {
        margin: 0 0 0.5rem 0;
        font-size: 0.875rem;
        color: #966b00;
    }

    .error-banner ul {
        margin: 0;
        padding-left: 1.5rem;
        font-size: 0.875rem;
        color: #966b00;
    }

    .content {
        flex: 1;
        display: flex;
        overflow: hidden;
    }

    .left-panel {
        width: 300px;
        display: flex;
        flex-direction: column;
        overflow: hidden;
    }

    .middle-panel {
        flex: 1;
        display: flex;
        flex-direction: column;
        overflow: hidden;
    }

    .empty-state {
        flex: 1;
        display: flex;
        flex-direction: column;
        align-items: center;
        justify-content: center;
        text-align: center;
        padding: 2rem;
        color: #666;
    }

    .empty-state h2 {
        margin: 0 0 0.5rem 0;
        color: #333;
    }

    .empty-state p {
        margin: 0;
        font-size: 0.875rem;
    }

    .debug-panel {
        position: fixed;
        bottom: 0;
        left: 0;
        right: 0;
        height: 200px;
        background: #1e1e1e;
        border-top: 2px solid #0078d4;
        display: flex;
        flex-direction: column;
        z-index: 1000;
    }

    .debug-log {
        flex: 1;
        overflow-y: auto;
        padding: 0.5rem;
        font-family: "Consolas", "Monaco", "Courier New", monospace;
        font-size: 0.75rem;
        color: #d4d4d4;
    }

    .debug-entry {
        padding: 2px 4px;
        border-bottom: 1px solid #2a2a2a;
    }

    .debug-entry:hover {
        background: #2a2a2a;
    }
</style>
