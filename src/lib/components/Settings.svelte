<script lang="ts">
    import { open } from "@tauri-apps/plugin-dialog";
    import { employeeFolderPath } from "../stores";

    let currentPath = "";

    employeeFolderPath.subscribe((value) => {
        currentPath = value;
    });

    async function selectFolder() {
        const selected = await open({
            directory: true,
            multiple: false,
            title: "Select Employee Folder Path",
        });

        if (selected) {
            currentPath = selected;
            employeeFolderPath.set(selected);
            localStorage.setItem("employeeFolderPath", selected);
        }
    }
</script>

<div class="settings">
    <h2>Settings</h2>

    <div class="setting-group">
        <label for="employee-path">Employee Folder Path</label>
        <div class="path-selector">
            <input
                id="employee-path"
                type="text"
                value={currentPath}
                readonly
                placeholder="No folder selected"
            />
            <button on:click={selectFolder}>Browse...</button>
        </div>
        <p class="help-text">
            Select the root folder containing client case directories
        </p>
    </div>
</div>

<style>
    .settings {
        padding: 2rem;
        max-width: 800px;
    }

    h2 {
        margin: 0 0 2rem 0;
        font-size: 1.5rem;
        font-weight: 600;
    }

    .setting-group {
        margin-bottom: 2rem;
    }

    label {
        display: block;
        margin-bottom: 0.5rem;
        font-weight: 500;
        color: #333;
    }

    .path-selector {
        display: flex;
        gap: 0.5rem;
    }

    input[type="text"] {
        flex: 1;
        padding: 0.5rem;
        border: 1px solid #ddd;
        border-radius: 4px;
        font-size: 0.875rem;
        background: #f5f5f5;
    }

    button {
        padding: 0.5rem 1.5rem;
        background: #0078d4;
        color: white;
        border: none;
        border-radius: 4px;
        font-size: 0.875rem;
        font-weight: 600;
        cursor: pointer;
        transition: background 0.2s;
    }

    button:hover {
        background: #106ebe;
    }

    .help-text {
        margin: 0.5rem 0 0 0;
        font-size: 0.75rem;
        color: #666;
    }
</style>
