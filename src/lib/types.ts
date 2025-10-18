export interface Form {
  description: string;
  date: string;
  to: string;
  from: string;
  docType: DocType;
  privileged: boolean;
  saved: boolean;
}

export type DocType =
  | "Misc."
  | "Discovery"
  | "General Correspondence"
  | "Internal Forms"
  | "Pleadings"
  | "Evidence";

export interface ToProcess {
  name: string;
  path: string;
  form: Form;
}

export interface Case {
  folderName: string;
  folderPath: string;
  caseNumber: string;
  excelFilePath: string;
  toProcessPath: string;
  pdfPath: string;
  filesToProcess: ToProcess[];
}

export interface ProcessError {
  fileName: string;
  error: string;
}

export interface ScanResult {
  cases: Case[];
  errors: string[];
  warnings: string[];
}

export interface SaveResult {
  success: boolean;
  errors: ProcessError[];
}

export function createEmptyForm(): Form {
  return {
    description: "",
    date: new Date().toLocaleDateString("en-US"),
    to: "",
    from: "",
    docType: "Misc.",
    privileged: false,
    saved: false,
  };
}
