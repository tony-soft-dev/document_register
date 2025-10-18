<script lang="ts">
    import { onMount } from "svelte";
    import { invoke } from "@tauri-apps/api/core";
    import CaseTreeView from "../lib/components/CaseTreeView.svelte";
    import DocumentForm from "../lib/components/DocumentForm.svelte";
    import FilePreview from "../lib/components/FilePreview.svelte";
    import Settings from "../lib/components/Settings.svelte";
    import {
        cases,
        currentCaseIndex,
        selectedFileIndex,
        employeeFolderPath,
        isScanning,
    } from "../lib/stores";
    import type { Case, ScanResult, ToProcess, SaveResult } from "../lib/types";

    let currentView: "main" | "settings" = "main";
    let localCases: Case[] = [];
    let localCaseIndex = 0;
    let localSelectedIndex = -1;
    let localPath = "";
    let scanning = false;
    let errorMessages: string[] = [];
    let warningMessages: string[] = [];
    let selectedFile: ToProcess | null = null;

    // Subscribe to stores
    cases.subscribe((value) => {
        localCases = value;
        updateSelectedFile();
    });
    currentCaseIndex.subscribe((value) => {
        localCaseIndex = value;
        updateSelectedFile();
    });
    selectedFileIndex.subscribe((value) => {
        localSelectedIndex = value;
        updateSelectedFile();
    });
    employeeFolderPath.subscribe((value) => (localPath = value));
    isScanning.subscribe((value) => (scanning = value));

    onMount(() => {
        const savedPath = localStorage.getItem("employeeFolderPath");
        if (savedPath) {
            employeeFolderPath.set(savedPath);
        }
    });

    function updateSelectedFile() {
        if (localCaseIndex >= 0 && localCaseIndex < localCases.length) {
            const currentCase = localCases[localCaseIndex];
            if (
                localSelectedIndex >= 0 &&
                localSelectedIndex < currentCase.filesToProcess.length
            ) {
                selectedFile = currentCase.filesToProcess[localSelectedIndex];
            } else {
                selectedFile = null;
            }
        } else {
            selectedFile = null;
        }
    }

    async function handleScan() {
        if (!localPath) {
            alert("Please set the employee folder path in Settings first");
            return;
        }

        isScanning.set(true);
        errorMessages = [];
        warningMessages = [];

        try {
            const result: ScanResult = await invoke("scan_cases", {
                employeeFolderPath: localPath,
            });

            cases.set(result.cases);
            currentCaseIndex.set(result.cases.length > 0 ? 0 : -1);
            selectedFileIndex.set(
                result.cases.length > 0 &&
                    result.cases[0].filesToProcess.length > 0
                    ? 0
                    : -1,
            );

            if (result.warnings && result.warnings.length > 0) {
                warningMessages = result.warnings;
            }

            if (result.errors && result.errors.length > 0) {
                errorMessages = result.errors;
            }

            if (result.cases.length === 0) {
                alert(
                    "No cases with files to process were found. Check the errors below for details.",
                );
            }
        } catch (error) {
            alert(`Error scanning: ${error}`);
        } finally {
            isScanning.set(false);
        }
    }

    function handlePrevious() {
        if (localCaseIndex > 0) {
            const newIndex = localCaseIndex - 1;
            currentCaseIndex.set(newIndex);
            // Auto-select first file in the new case
            if (localCases[newIndex].filesToProcess.length > 0) {
                selectedFileIndex.set(0);
            } else {
                selectedFileIndex.set(-1);
            }
        }
    }

    function handleNext() {
        if (localCaseIndex < localCases.length - 1) {
            const newIndex = localCaseIndex + 1;
            currentCaseIndex.set(newIndex);
            // Auto-select first file in the new case
            if (localCases[newIndex].filesToProcess.length > 0) {
                selectedFileIndex.set(0);
            } else {
                selectedFileIndex.set(-1);
            }
        }
    }

    function handleFileSelect(filePath: string, index: number) {
        selectedFileIndex.set(index);
    }

    function handleFormSave() {
        // Update the cases store to trigger reactivity
        cases.set([...localCases]);
    }

    async function handleSaveAll() {
        if (localCaseIndex < 0 || localCaseIndex >= localCases.length) {
            return;
        }

        const currentCase = localCases[localCaseIndex];
        const savedFiles = currentCase.filesToProcess.filter(
            (f) => f.form.saved,
        );

        if (savedFiles.length === 0) {
            alert(
                'No forms have been marked as saved yet. Click "Save" on individual forms first.',
            );
            return;
        }

        // Show summary of what will be processed
        const summary = savedFiles
            .map(
                (f, idx) =>
                    `${idx + 1}. ${f.name}\n   Description: ${f.form.description}\n   Type: ${f.form.docType}`,
            )
            .join("\n\n");

        if (
            !confirm(
                `Ready to process ${savedFiles.length} document(s):\n\n${summary}\n\nThese will be registered in the Excel sheet and moved to the PDF folder. Continue?`,
            )
        ) {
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

    $: currentCase =
        localCaseIndex >= 0 && localCaseIndex < localCases.length
            ? localCases[localCaseIndex]
            : null;

    $: canNavigate = localCases.length > 0;
</script>

<div class="app">
    <header>
        <div class="logo-container">
            <img src="/doc_reg_logo.png" alt="Document Register" class="logo" />
            <h1>Document Register</h1>
        </div>
        <nav>
            <button
                class="nav-btn {currentView === 'main' ? 'active' : ''}"
                onclick={() => (currentView = "main")}
            >
                Main
            </button>
            <button
                class="nav-btn {currentView === 'settings' ? 'active' : ''}"
                onclick={() => (currentView = "settings")}
            >
                Settings
            </button>
        </nav>
    </header>

    {#if currentView === "settings"}
        <Settings />
    {:else}
        <div class="toolbar">
            <button
                onclick={handleScan}
                disabled={scanning || !localPath}
                class="scan-btn"
            >
                {scanning ? "🔄 Scanning..." : "▶ Scan Cases"}
            </button>

            {#if canNavigate}
                <div class="navigation">
                    <button
                        onclick={handlePrevious}
                        disabled={localCaseIndex === 0}
                        class="nav-control"
                    >
                        ← Previous
                    </button>
                    <span class="case-info">
                        Case {localCaseIndex + 1} of {localCases.length}
                        {#if currentCase}
                            — {currentCase.folderName}
                        {/if}
                    </span>
                    <button
                        onclick={handleNext}
                        disabled={localCaseIndex === localCases.length - 1}
                        class="nav-control"
                    >
                        Next →
                    </button>
                </div>

                <button onclick={handleSaveAll} class="save-all-btn">
                    💾 Process Saved
                </button>
            {/if}
        </div>

        {#if warningMessages.length > 0}
            <div class="warning-banner">
                <h3>⚠️ Warnings (Automatic Corrections Applied):</h3>
                <ul>
                    {#each warningMessages as warning}
                        <li>{warning}</li>
                    {/each}
                </ul>
            </div>
        {/if}

        {#if errorMessages.length > 0}
            <div class="error-banner">
                <h3>❌ Errors (Cases Skipped):</h3>
                <ul>
                    {#each errorMessages as error}
                        <li>{error}</li>
                    {/each}
                </ul>
            </div>
        {/if}

        <main class="content">
            {#if currentCase}
                <!-- Three-panel WinUI3-style layout -->
                <div class="panel-container">
                    <!-- LEFT PANEL: Tree View -->
                    <div class="left-panel">
                        <CaseTreeView
                            {currentCase}
                            selectedFilePath={selectedFile?.path || null}
                            onFileSelect={handleFileSelect}
                        />
                    </div>

                    <!-- CENTER PANEL: Form -->
                    <div class="center-panel">
                        <DocumentForm
                            form={selectedFile?.form || null}
                            disabled={localSelectedIndex === -1}
                            onSave={handleFormSave}
                        />
                    </div>

                    <!-- RIGHT PANEL: Preview -->
                    <div class="right-panel">
                        <FilePreview
                            filePath={selectedFile?.path || null}
                            fileName={selectedFile?.name || ""}
                        />
                    </div>
                </div>
            {:else}
                <div class="empty-state">
                    <h2>No Cases Loaded</h2>
                    <p>
                        Click "Scan Cases" to discover documents ready for
                        processing.
                    </p>
                    <p class="help-text">
                        Make sure you've set the employee folder path in
                        Settings first.
                    </p>
                </div>
            {/if}
        </main>
    {/if}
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

    .logo-container {
        display: flex;
        align-items: center;
        gap: 1rem;
    }

    .logo {
        height: 40px;
        width: auto;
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

    .scan-btn {
        font-size: 0.9375rem !important;
    }

    .navigation {
        flex: 1;
        display: flex;
        align-items: center;
        gap: 1rem;
    }

    .nav-control {
        min-width: 100px;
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

    .warning-banner {
        background: #e6f3ff;
        border: 1px solid #0078d4;
        border-left: 4px solid #0078d4;
        padding: 1rem 2rem;
        margin: 0;
        max-height: 200px;
        overflow-y: auto;
    }

    .warning-banner h3 {
        margin: 0 0 0.5rem 0;
        font-size: 0.875rem;
        color: #004578;
        position: sticky;
        top: 0;
        background: #e6f3ff;
        padding-bottom: 0.5rem;
        z-index: 1;
    }

    .warning-banner ul {
        margin: 0;
        padding-left: 1.5rem;
        font-size: 0.875rem;
        color: #004578;
    }

    .error-banner {
        background: #fff4ce;
        border: 1px solid #ffd83d;
        border-left: 4px solid #ffd83d;
        padding: 1rem 2rem;
        margin: 0;
        max-height: 200px;
        overflow-y: auto;
    }

    .error-banner h3 {
        margin: 0 0 0.5rem 0;
        font-size: 0.875rem;
        color: #966b00;
        position: sticky;
        top: 0;
        background: #fff4ce;
        padding-bottom: 0.5rem;
        z-index: 1;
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

    .panel-container {
        display: flex;
        width: 100%;
        height: 100%;
    }

    .left-panel {
        width: 350px;
        min-width: 300px;
        max-width: 450px;
        display: flex;
        flex-direction: column;
        overflow: hidden;
        background: white;
        border-right: 1px solid #ddd;
    }

    .center-panel {
        flex: 1;
        min-width: 400px;
        display: flex;
        flex-direction: column;
        overflow: hidden;
        background: #f9f9f9;
    }

    .right-panel {
        width: 500px;
        min-width: 400px;
        max-width: 700px;
        display: flex;
        flex-direction: column;
        overflow: hidden;
        background: white;
        border-left: 1px solid #ddd;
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
        margin: 0.5rem 0;
        font-size: 0.875rem;
    }

    .empty-state .help-text {
        color: #999;
        font-size: 0.8125rem;
    }
</style>
