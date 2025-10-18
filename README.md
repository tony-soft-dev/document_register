# Document Register - Tauri + Svelte Edition

A cross-platform desktop application built with Tauri and Svelte for managing legal case document registration. This is a modern reimplementation of the original WinUI 3 DocumentRegister application.

## Features

- Scan case folders for documents awaiting registration
- Preview PDF and image files directly in the app
- Fill out document metadata forms (description, date, parties, type, privilege status)
- Batch process multiple documents across multiple cases
- Automatically move processed files to designated folders
- Cross-platform support (Windows, macOS, Linux)

## Prerequisites

- Node.js (v16 or higher)
- npm
- Rust (latest stable version)
- For Windows: Visual Studio Build Tools with C++ development tools

## Installation & Running

```bash
# Install dependencies
npm install

# Run in development mode
npm run tauri dev

# Build for production
npm run tauri build
```

## Usage

### Initial Setup

1. Launch the application
2. Click on **Settings** in the top navigation
3. Click **Browse...** and select your employee folder path (the root folder containing all case directories)
4. Return to **Main** view

### Folder Structure Convention

The application expects case folders to follow this structure:

```
EmployeeFolderPath/
└── [ClientName][CaseNumber]/
    ├── *.xlsx              # Excel register file
    ├── to be processed/    # Files awaiting registration
    └── PDF/               # Destination for processed files
```

**Case Number Format**: Must be in the format `[CaseNumber]` within the folder name (e.g., `Client Smith [12-345]`)

### Processing Documents

1. Click **Scan Cases** to find all cases with files to process
2. Navigate through cases using **Previous** / **Next** buttons
3. Select a file from the list on the left
4. View the file preview on the right (PDFs and images supported)
5. Fill out the document information form
6. Click **Save Form** to mark the document as ready for processing
7. Repeat for all files in the case
8. Click **Save All** to process all marked files

## Technologies Used

**Frontend:** Svelte, TypeScript, CSS
**Backend:** Tauri, Rust, rust_xlsxwriter, regex, chrono
**Build Tools:** Vite, npm

## Recommended IDE Setup

[VS Code](https://code.visualstudio.com/) + [Svelte](https://marketplace.visualstudio.com/items?itemName=svelte.svelte-vscode) + [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode) + [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)

## License

MIT
