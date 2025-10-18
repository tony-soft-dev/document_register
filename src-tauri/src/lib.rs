use calamine::{open_workbook, Data, Reader, Xlsx};
use regex::Regex;
use rust_xlsxwriter::Workbook;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct Form {
    description: String,
    date: String,
    to: String,
    from: String,
    doc_type: String,
    privileged: bool,
    saved: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct ToProcess {
    name: String,
    path: String,
    form: Form,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct Case {
    folder_name: String,
    folder_path: String,
    case_number: String,
    excel_file_path: String,
    to_process_path: String,
    pdf_path: String,
    files_to_process: Vec<ToProcess>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ScanResult {
    cases: Vec<Case>,
    errors: Vec<String>,
    warnings: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProcessError {
    file_name: String,
    error: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SaveResult {
    success: bool,
    errors: Vec<ProcessError>,
}

// Extract case number from folder name (e.g., "[12-345]" -> "12345")
fn extract_case_number(folder_name: &str) -> String {
    let re = Regex::new(r"\[([^\]]+)\]").unwrap();
    if let Some(caps) = re.captures(folder_name) {
        caps.get(1)
            .map(|m| m.as_str().replace("-", ""))
            .unwrap_or_default()
    } else {
        String::new()
    }
}

// Check if a directory has files to process (excluding .db files)
fn has_files_to_process(path: &Path) -> bool {
    if let Ok(entries) = fs::read_dir(path) {
        for entry in entries.flatten() {
            if let Ok(file_type) = entry.file_type() {
                if file_type.is_file() {
                    // Check extension - files without extensions are allowed
                    let should_include = match entry.path().extension() {
                        Some(ext) => ext.to_string_lossy().to_lowercase() != "db",
                        None => true, // Files without extensions are allowed
                    };

                    if should_include {
                        return true;
                    }
                }
            }
        }
    }
    false
}

// Find Excel file in directory
fn find_excel_file(dir: &Path) -> Option<PathBuf> {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            if let Ok(file_type) = entry.file_type() {
                if file_type.is_file() {
                    if let Some(ext) = entry.path().extension() {
                        let ext_str = ext.to_string_lossy().to_lowercase();
                        if ext_str == "xlsx" || ext_str == "xls" {
                            return Some(entry.path());
                        }
                    }
                }
            }
        }
    }
    None
}

// Get files from "To be processed" directory
fn get_files_to_process(to_process_path: &Path) -> Vec<ToProcess> {
    let mut files = Vec::new();

    if let Ok(entries) = fs::read_dir(to_process_path) {
        for entry in entries.flatten() {
            if let Ok(file_type) = entry.file_type() {
                if file_type.is_file() {
                    let path = entry.path();

                    // Check if file should be included (not .db)
                    let should_include = match path.extension() {
                        Some(ext) => ext.to_string_lossy().to_lowercase() != "db",
                        None => true, // Files without extensions are allowed
                    };

                    if should_include {
                        if let Some(name) = path.file_name() {
                            let name_str = name.to_string_lossy().to_string();
                            // Get filename without extension for default description
                            let description = path
                                .file_stem()
                                .map(|s| s.to_string_lossy().to_string())
                                .unwrap_or_else(|| name_str.clone());

                            files.push(ToProcess {
                                name: name_str,
                                path: path.to_string_lossy().to_string(),
                                form: Form {
                                    description,
                                    date: chrono::Local::now().format("%Y-%m-%d").to_string(),
                                    to: String::new(),
                                    from: String::new(),
                                    doc_type: "Misc.".to_string(),
                                    privileged: false,
                                    saved: false,
                                },
                            });
                        }
                    }
                }
            }
        }
    }

    files
}

// Find and rename "to be processed" folder variations to "To be processed"
// Returns (Option<PathBuf>, Option<String>) where:
// - First element is the path to the "To be processed" folder (after renaming if needed)
// - Second element is an optional warning message if renaming occurred or failed
fn find_and_normalize_to_process_folder(case_path: &Path) -> (Option<PathBuf>, Option<String>) {
    let standard_name = "Docs to be processed";
    let standard_path = case_path.join(standard_name);

    // If the standard name already exists, return it
    if standard_path.exists() && standard_path.is_dir() {
        return (Some(standard_path), None);
    }

    // Look for variations of the folder name
    if let Ok(entries) = fs::read_dir(case_path) {
        for entry in entries.flatten() {
            if let Ok(file_type) = entry.file_type() {
                if file_type.is_dir() {
                    let dir_name = entry.file_name().to_string_lossy().to_string();
                    let dir_name_lower = dir_name.to_lowercase();

                    // Check if this is a variation of "to be processed"
                    if dir_name_lower == "docs to be processed"
                        || dir_name_lower == "docstobeprocessed"
                        || dir_name_lower == "docs_to_be_processed"
                        || dir_name_lower == "to-be-processed"
                        || dir_name_lower
                            .replace(" ", "")
                            .replace("_", "")
                            .replace("-", "")
                            == "tobeprocessed"
                    {
                        // Found a variation, attempt to rename it
                        let old_path = entry.path();

                        match fs::rename(&old_path, &standard_path) {
                            Ok(_) => {
                                let warning = format!(
                                    "Renamed folder '{}' to '{}' in case: {}",
                                    dir_name,
                                    standard_name,
                                    case_path.file_name().unwrap_or_default().to_string_lossy()
                                );
                                return (Some(standard_path), Some(warning));
                            }
                            Err(e) => {
                                let error = format!(
                                    "Found folder '{}' but failed to rename to '{}' in case {}: {}",
                                    dir_name,
                                    standard_name,
                                    case_path.file_name().unwrap_or_default().to_string_lossy(),
                                    e
                                );
                                return (Some(old_path), Some(error));
                            }
                        }
                    }
                }
            }
        }
    }

    // No matching folder found
    (None, None)
}

#[tauri::command]
fn scan_cases(employee_folder_path: String) -> Result<ScanResult, String> {
    let mut cases = Vec::new();
    let mut errors = Vec::new();
    let mut warnings = Vec::new();

    let root_path = Path::new(&employee_folder_path);

    if !root_path.exists() {
        return Err(format!("Path does not exist: {}", employee_folder_path));
    }

    match fs::read_dir(root_path) {
        Ok(entries) => {
            for entry in entries.flatten() {
                if let Ok(file_type) = entry.file_type() {
                    if file_type.is_dir() {
                        let case_path = entry.path();
                        let folder_name = entry.file_name().to_string_lossy().to_string();

                        // Find and normalize "to be processed" folder
                        let (to_process_path_opt, rename_warning) =
                            find_and_normalize_to_process_folder(&case_path);

                        // Add any warning from the rename operation
                        if let Some(warning) = rename_warning {
                            warnings.push(warning);
                        }

                        // Process the case if we found a valid folder
                        if let Some(to_process_path) = to_process_path_opt {
                            // Check if the folder has files to process
                            if has_files_to_process(&to_process_path) {
                                // Extract case number from folder name
                                let case_number = extract_case_number(&folder_name);

                                // Find Excel file
                                let excel_file = find_excel_file(&case_path);

                                if let Some(excel_path) = excel_file {
                                    let pdf_path = case_path.join("PDF");

                                    // Ensure PDF directory exists
                                    if !pdf_path.exists() {
                                        let _ = fs::create_dir(&pdf_path);
                                    }

                                    // Get files to process
                                    let files_to_process = get_files_to_process(&to_process_path);

                                    cases.push(Case {
                                        folder_name: folder_name.clone(),
                                        folder_path: case_path.to_string_lossy().to_string(),
                                        case_number,
                                        excel_file_path: excel_path.to_string_lossy().to_string(),
                                        to_process_path: to_process_path
                                            .to_string_lossy()
                                            .to_string(),
                                        pdf_path: pdf_path.to_string_lossy().to_string(),
                                        files_to_process,
                                    });
                                } else {
                                    errors.push(format!(
                                        "Case '{}': No Excel file (.xlsx or .xls) found in case folder",
                                        folder_name
                                    ));
                                }
                            }
                        } else {
                            errors.push(format!(
                                "Case '{}': No 'Docs to be processed' folder found",
                                folder_name
                            ));
                        }
                    }
                }
            }
        }
        Err(e) => return Err(format!("Failed to read directory: {}", e)),
    }

    Ok(ScanResult {
        cases,
        errors,
        warnings,
    })
}

// Helper function to generate document name: case_number.mmddyy.index
fn generate_document_name(case_number: &str, date: &str, index: usize) -> String {
    // Try to parse date from YYYY-MM-DD format (HTML date input format)
    if date.contains('-') {
        let date_parts: Vec<&str> = date.split('-').collect();
        if date_parts.len() == 3 {
            let year = &date_parts[0][date_parts[0].len().saturating_sub(2)..]; // Get last 2 digits of year
            let month = date_parts[1];
            let day = date_parts[2];
            return format!("{}.{}{}{}.{}", case_number, month, day, year, index);
        }
    }

    // Try to parse date from MM/DD/YYYY format
    if date.contains('/') {
        let date_parts: Vec<&str> = date.split('/').collect();
        if date_parts.len() == 3 {
            // Ensure month and day are 2 digits with leading zeros if needed
            let month = format!("{:0>2}", date_parts[0]);
            let day = format!("{:0>2}", date_parts[1]);
            let year = &date_parts[2][date_parts[2].len().saturating_sub(2)..]; // Get last 2 digits of year
            return format!("{}.{}{}{}.{}", case_number, month, day, year, index);
        }
    }

    // Fallback if date format is unexpected
    format!(
        "{}.{}.{}",
        case_number,
        date.replace(&['-', '/'][..], ""),
        index
    )
}

// Helper function to convert date from YYYY-MM-DD to MM/DD/YYYY
fn convert_date_to_excel_format(date: &str) -> String {
    // If date is in YYYY-MM-DD format, convert to MM/DD/YYYY
    if date.contains('-') {
        let date_parts: Vec<&str> = date.split('-').collect();
        if date_parts.len() == 3 {
            let year = date_parts[0];
            let month = date_parts[1];
            let day = date_parts[2];
            return format!("{}/{}/{}", month, day, year);
        }
    }

    // If already in MM/DD/YYYY or other format, return as-is
    date.to_string()
}

// Helper function to count existing documents for today in the Excel sheet
fn count_todays_documents(excel_path: &Path, _case_number: &str) -> Result<usize, String> {
    let today = chrono::Local::now().format("%m/%d/%Y").to_string();

    // Try to open and read the Excel file
    let mut workbook: Xlsx<_> = match open_workbook(excel_path) {
        Ok(wb) => wb,
        Err(_) => return Ok(0), // If can't open, assume 0 documents
    };

    // Get the first worksheet
    let sheet_names = workbook.sheet_names().to_vec();
    if sheet_names.is_empty() {
        return Ok(0);
    }

    let range = match workbook.worksheet_range(&sheet_names[0]) {
        Ok(range) => range,
        Err(_) => return Ok(0),
    };

    let mut count = 0;
    // Count rows where the date matches today (DATE column is at index 2)
    for row in range.rows().skip(1) {
        // Skip header row
        if row.len() > 2 {
            // Check if this row is for today
            if let Data::String(date_str) = row.get(2).unwrap_or(&Data::Empty) {
                if date_str == &today {
                    count += 1;
                }
            }
        }
    }

    Ok(count)
}

// Helper function to generate a unique filename if a duplicate exists
// Returns the final filename (with or without duplicate suffix)
fn get_unique_filename(pdf_path: &Path, base_name: &str, extension: &str) -> String {
    let initial_filename = format!("{}.{}", base_name, extension);
    let initial_path = pdf_path.join(&initial_filename);

    // If file doesn't exist, use the original name
    if !initial_path.exists() {
        return initial_filename;
    }

    // File exists, find the next available duplicate index
    let mut duplicate_index = 1;
    loop {
        let duplicate_filename =
            format!("{}-duplicate-{}.{}", base_name, duplicate_index, extension);
        let duplicate_path = pdf_path.join(&duplicate_filename);

        if !duplicate_path.exists() {
            return duplicate_filename;
        }

        duplicate_index += 1;
    }
}

#[tauri::command]
fn save_changes(case_data: Case) -> Result<SaveResult, String> {
    let mut errors = Vec::new();

    // Filter files that have been marked as saved
    let files_to_save: Vec<&ToProcess> = case_data
        .files_to_process
        .iter()
        .filter(|f| f.form.saved)
        .collect();

    if files_to_save.is_empty() {
        return Ok(SaveResult {
            success: true,
            errors: Vec::new(),
        });
    }

    let excel_path = Path::new(&case_data.excel_file_path);

    // Read existing Excel data
    let mut existing_data: Vec<Vec<String>> = Vec::new();

    if excel_path.exists() {
        let mut workbook: Xlsx<_> = match open_workbook(excel_path) {
            Ok(wb) => wb,
            Err(e) => {
                return Err(format!("Failed to open Excel file: {}", e));
            }
        };

        let sheet_names = workbook.sheet_names().to_vec();
        if !sheet_names.is_empty() {
            let range = match workbook.worksheet_range(&sheet_names[0]) {
                Ok(range) => range,
                Err(e) => {
                    return Err(format!("Failed to read worksheet: {}", e));
                }
            };

            // Read all existing rows
            for row in range.rows() {
                let row_data: Vec<String> = row
                    .iter()
                    .map(|cell| match cell {
                        Data::String(s) => s.clone(),
                        Data::Float(f) => f.to_string(),
                        Data::Int(i) => i.to_string(),
                        Data::Bool(b) => b.to_string(),
                        Data::DateTime(dt) => format!("{:?}", dt),
                        Data::DateTimeIso(s) => s.clone(),
                        Data::DurationIso(s) => s.clone(),
                        Data::Error(_) => String::new(),
                        Data::Empty => String::new(),
                    })
                    .collect();
                existing_data.push(row_data);
            }
        }
    }

    // Get starting index for today's documents
    let mut doc_index = match count_todays_documents(excel_path, &case_data.case_number) {
        Ok(count) => count + 1,
        Err(_) => 1,
    };

    // Process each saved file
    for file in files_to_save.iter() {
        let source_path = Path::new(&file.path);

        // Generate new document name and preserve original extension
        let doc_name = generate_document_name(&case_data.case_number, &file.form.date, doc_index);
        let original_extension = source_path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("pdf");

        // Check for duplicates and get unique filename
        let pdf_path = Path::new(&case_data.pdf_path);
        let new_file_name = get_unique_filename(pdf_path, &doc_name, original_extension);
        let dest_path = pdf_path.join(&new_file_name);

        // Rename and move file to PDF folder
        match fs::rename(source_path, &dest_path) {
            Ok(_) => {
                // Add new row to Excel data with correct column order:
                // LINK, DESCRIPTION, DATE, TO, FROM, TYPE, PRIVILEGED
                let privileged_str = if file.form.privileged { "Yes" } else { "No" };

                // Create relative path from Excel file to PDF folder
                let relative_path = format!("PDF\\{}", new_file_name);

                // Convert date to MM/DD/YYYY format for Excel
                let excel_date = convert_date_to_excel_format(&file.form.date);

                // Extract filename without extension for the hyperlink display text
                let link_display_name = Path::new(&new_file_name)
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or(&doc_name);

                let new_row = vec![
                    format!(
                        "=HYPERLINK(\"{}\", \"{}\")",
                        relative_path, link_display_name
                    ), // LINK
                    file.form.description.clone(), // DESCRIPTION
                    excel_date,                    // DATE
                    file.form.to.clone(),          // TO
                    file.form.from.clone(),        // FROM
                    file.form.doc_type.clone(),    // TYPE
                    privileged_str.to_string(),    // PRIVILEGED
                ];
                existing_data.push(new_row);

                doc_index += 1;
            }
            Err(e) => {
                errors.push(ProcessError {
                    file_name: file.name.clone(),
                    error: format!("Failed to move file: {}", e),
                });
            }
        }
    }

    // Write updated data back to Excel
    if errors.is_empty() {
        let mut workbook = Workbook::new();
        let worksheet = workbook.add_worksheet();

        // Write all rows (including existing + new)
        for (row_idx, row_data) in existing_data.iter().enumerate() {
            for (col_idx, cell_value) in row_data.iter().enumerate() {
                // Check if this is a formula (starts with =)
                if cell_value.starts_with('=') {
                    // Write as formula (for hyperlinks in first column)
                    let _ = worksheet.write_formula(
                        row_idx as u32,
                        col_idx as u16,
                        cell_value.as_str(),
                    );
                } else {
                    // Write as regular string
                    let _ = worksheet.write_string(row_idx as u32, col_idx as u16, cell_value);
                }
            }
        }

        // Save the workbook
        if let Err(e) = workbook.save(&case_data.excel_file_path) {
            return Err(format!("Failed to save Excel file: {}", e));
        }
    }

    Ok(SaveResult {
        success: errors.is_empty(),
        errors,
    })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .invoke_handler(tauri::generate_handler![scan_cases, save_changes])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
