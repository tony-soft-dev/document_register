<script lang="ts">
    import { convertFileSrc } from "@tauri-apps/api/core";

    export let filePath: string | null = null;
    export let fileName: string = "";

    let fileType: "pdf" | "image" | "unsupported" = "unsupported";
    let fileUrl: string = "";

    $: {
        if (filePath) {
            const ext = filePath.toLowerCase().split(".").pop();
            if (ext === "pdf") {
                fileType = "pdf";
            } else if (
                ["jpg", "jpeg", "png", "gif", "bmp"].includes(ext || "")
            ) {
                fileType = "image";
            } else {
                fileType = "unsupported";
            }
            fileUrl = convertFileSrc(filePath);
        }
    }
</script>

<div class="file-preview">
    <div class="preview-header">
        <h3>Preview</h3>
        {#if fileName}
            <span class="file-name">{fileName}</span>
        {/if}
    </div>

    <div class="preview-content">
        {#if !filePath}
            <p class="empty-message">No file selected</p>
        {:else if fileType === "pdf"}
            <iframe src={fileUrl} title="PDF Preview"></iframe>
        {:else if fileType === "image"}
            <img src={fileUrl} alt={fileName} />
        {:else}
            <p class="unsupported-message">
                Preview not available for this file type
            </p>
        {/if}
    </div>
</div>

<style>
    .file-preview {
        display: flex;
        flex-direction: column;
        height: 100%;
        background: #f5f5f5;
    }

    .preview-header {
        padding: 1rem;
        background: white;
        border-bottom: 1px solid #ddd;
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 1rem;
    }

    h3 {
        margin: 0;
        font-size: 1rem;
        font-weight: 600;
    }

    .file-name {
        font-size: 0.875rem;
        color: #666;
        overflow: hidden;
        text-overflow: ellipsis;
        white-space: nowrap;
    }

    .preview-content {
        flex: 1;
        display: flex;
        align-items: center;
        justify-content: center;
        overflow: hidden;
        background: #fff;
        margin: 1rem;
        border: 1px solid #ddd;
        border-radius: 4px;
    }

    .empty-message,
    .unsupported-message {
        text-align: center;
        color: #999;
        padding: 2rem;
        margin: 0;
    }

    iframe {
        width: 100%;
        height: 100%;
        border: none;
    }

    img {
        max-width: 100%;
        max-height: 100%;
        object-fit: contain;
    }
</style>
