use crate::models::*;
use anyhow::{anyhow, Result};
use calamine::{Reader, Xlsx, open_workbook, DataType};
use csv::ReaderBuilder;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

pub struct FileParser;

impl FileParser {
    pub fn new() -> Self {
        Self
    }

    pub fn parse_csv(
        &self,
        file_path: &str,
        delimiter: Option<String>,
        has_header: Option<bool>,
    ) -> Result<ParsedData> {
        let delimiter = delimiter
            .and_then(|d| d.chars().next())
            .unwrap_or(',');
        let has_header = has_header.unwrap_or(true);

        let file = File::open(file_path)?;
        let mut rdr = ReaderBuilder::new()
            .delimiter(delimiter as u8)
            .has_headers(has_header)
            .from_reader(file);

        let headers = if has_header {
            rdr.headers()?.iter().map(|s| s.to_string()).collect()
        } else {
            // Generate column names like col1, col2, etc.
            let first_record = rdr.records().next();
            if let Some(Ok(record)) = first_record {
                (1..=record.len()).map(|i| format!("col{}", i)).collect()
            } else {
                vec![]
            }
        };

        let mut rows: Vec<Vec<serde_json::Value>> = Vec::new();
        for result in rdr.records() {
            let record = result?;
            let row: Vec<serde_json::Value> = record
                .iter()
                .map(|field| self.parse_value(field))
                .collect();
            rows.push(row);
        }

        let data_types = self.infer_data_types(&headers, &rows);
        let row_count = rows.len();

        Ok(ParsedData {
            columns: headers,
            rows,
            row_count,
            data_types,
        })
    }

    pub fn parse_excel(&self, file_path: &str, sheet_name: Option<String>) -> Result<ParsedData> {
        let path = Path::new(file_path);
        let extension = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();

        match extension.as_str() {
            "xlsx" => self.parse_xlsx(file_path, sheet_name),
            "xls" => self.parse_xls(file_path, sheet_name),
            _ => Err(anyhow!("Unsupported Excel file format: {}", extension)),
        }
    }

    fn parse_xlsx(&self, file_path: &str, sheet_name: Option<String>) -> Result<ParsedData> {
        let mut workbook: Xlsx<_> = open_workbook(file_path)?;
        
        let range = if let Some(sheet_name) = sheet_name {
            workbook.worksheet_range(&sheet_name)
        } else {
            // Get the first sheet
            let sheet_names = workbook.sheet_names();
            if sheet_names.is_empty() {
                return Err(anyhow!("No sheets found in Excel file"));
            }
            workbook.worksheet_range(&sheet_names[0])
        };

        let range = range.map_err(|e| anyhow!("Error reading sheet: {}", e))?;

        let mut rows = range.rows();
        let headers: Vec<String> = if let Some(first_row) = rows.next() {
            first_row
                .iter()
                .enumerate()
                .map(|(i, cell): (usize, &calamine::Data)| {
                    cell.get_string()
                        .map(|s| s.to_string())
                        .unwrap_or_else(|| format!("col{}", i + 1))
                })
                .collect()
        } else {
            return Err(anyhow!("Empty Excel file"));
        };

        let mut data_rows: Vec<Vec<serde_json::Value>> = Vec::new();
        for row in rows {
            let data_row: Vec<serde_json::Value> = row
                .iter()
                .map(|cell| self.parse_cell_value(cell))
                .collect();
            data_rows.push(data_row);
        }

        let data_types = self.infer_data_types(&headers, &data_rows);
        let row_count = data_rows.len();

        Ok(ParsedData {
            columns: headers,
            rows: data_rows,
            row_count,
            data_types,
        })
    }

    fn parse_xls(&self, _file_path: &str, _sheet_name: Option<String>) -> Result<ParsedData> {
        // For older .xls files, we would need a different library
        // This is a placeholder implementation
        Err(anyhow!("XLS format not yet implemented. Please convert to XLSX."))
    }

    pub fn parse_access(
        &self,
        _file_path: &str,
        _table_name: Option<String>,
    ) -> Result<ParsedData> {
        // Access database parsing would require ODBC or a specialized library
        // This is a placeholder implementation
        Err(anyhow!(
            "Access database parsing requires ODBC setup. Please use a different format or configure ODBC."
        ))
    }

    pub fn get_csv_preview(&self, file_path: &str, max_rows: usize) -> Result<FilePreview> {
        let file = File::open(file_path)?;
        let reader = BufReader::new(file);
        let mut lines = reader.lines();

        let header_line = lines.next().ok_or_else(|| anyhow!("Empty file"))??;
        let headers: Vec<String> = header_line
            .split(',')
            .map(|s| s.trim().to_string())
            .collect();

        let mut rows: Vec<Vec<String>> = Vec::new();
        for (i, line) in lines.enumerate() {
            if i >= max_rows {
                break;
            }
            let line = line?;
            let row: Vec<String> = line
                .split(',')
                .map(|s| s.trim().to_string())
                .collect();
            rows.push(row);
        }

        // Count total rows
        let file = File::open(file_path)?;
        let reader = BufReader::new(file);
        let total_rows = reader.lines().count().saturating_sub(1); // Subtract header

        Ok(FilePreview {
            file_path: file_path.to_string(),
            file_type: "csv".to_string(),
            columns: headers.clone(),
            rows,
            total_rows,
            preview_rows: max_rows.min(total_rows),
        })
    }

    pub fn get_excel_preview(&self, file_path: &str, max_rows: usize) -> Result<FilePreview> {
        let mut workbook: Xlsx<_> = open_workbook(file_path)?;
        let sheet_names = workbook.sheet_names();
        
        if sheet_names.is_empty() {
            return Err(anyhow!("No sheets found in Excel file"));
        }

        let range = workbook
            .worksheet_range(&sheet_names[0])
            .map_err(|e| anyhow!("Could not read sheet: {}", e))?;

        let mut rows_iter = range.rows();
        let headers: Vec<String> = if let Some(first_row) = rows_iter.next() {
            let first_row: &[calamine::Data] = first_row;
            first_row
                .iter()
                .enumerate()
                .map(|(i, cell): (usize, &calamine::Data)| {
                    cell.get_string()
                        .map(|s| s.to_string())
                        .unwrap_or_else(|| format!("col{}", i + 1))
                })
                .collect()
        } else {
            vec![]
        };

        let mut rows: Vec<Vec<String>> = Vec::new();
        for (i, row) in rows_iter.enumerate() {
            if i >= max_rows {
                break;
            }
            let row: &[calamine::Data] = row;
            let row_data: Vec<String> = row
                .iter()
                .map(|cell: &calamine::Data| self.cell_to_string(cell))
                .collect();
            rows.push(row_data);
        }

        let total_rows = range.height().saturating_sub(1); // Subtract header

        Ok(FilePreview {
            file_path: file_path.to_string(),
            file_type: "excel".to_string(),
            columns: headers,
            rows,
            total_rows,
            preview_rows: max_rows.min(total_rows),
        })
    }

    pub fn get_access_preview(&self, _file_path: &str, _max_rows: usize) -> Result<FilePreview> {
        // Placeholder for Access preview
        Err(anyhow!("Access preview not yet implemented"))
    }

    fn parse_value(&self, value: &str) -> serde_json::Value {
        if value.is_empty() {
            return serde_json::Value::Null;
        }

        // Try integer
        if let Ok(i) = value.parse::<i64>() {
            return serde_json::Value::Number(i.into());
        }

        // Try float
        if let Ok(f) = value.parse::<f64>() {
            if let Some(num) = serde_json::Number::from_f64(f) {
                return serde_json::Value::Number(num);
            }
        }

        // Try boolean
        let lower = value.to_lowercase();
        if lower == "true" || lower == "yes" || lower == "1" {
            return serde_json::Value::Bool(true);
        }
        if lower == "false" || lower == "no" || lower == "0" {
            return serde_json::Value::Bool(false);
        }

        // Default to string
        serde_json::Value::String(value.to_string())
    }

    fn parse_cell_value(&self, cell: &calamine::Data) -> serde_json::Value {
        match cell {
            calamine::Data::Empty => serde_json::Value::Null,
            calamine::Data::String(s) => serde_json::Value::String(s.clone()),
            calamine::Data::Float(f) => {
                if let Some(num) = serde_json::Number::from_f64(*f) {
                    serde_json::Value::Number(num)
                } else {
                    serde_json::Value::Null
                }
            }
            calamine::Data::Int(i) => serde_json::Value::Number((*i).into()),
            calamine::Data::Bool(b) => serde_json::Value::Bool(*b),
            calamine::Data::DateTime(dt) => {
                serde_json::Value::String(dt.to_string())
            }
            calamine::Data::DateTimeIso(dt) => {
                serde_json::Value::String(dt.clone())
            }
            calamine::Data::DurationIso(d) => {
                serde_json::Value::String(d.clone())
            }
            calamine::Data::Error(e) => {
                serde_json::Value::String(format!("Error: {:?}", e))
            }
        }
    }

    fn cell_to_string(&self, cell: &calamine::Data) -> String {
        match cell {
            calamine::Data::Empty => "".to_string(),
            calamine::Data::String(s) => s.clone(),
            calamine::Data::Float(f) => f.to_string(),
            calamine::Data::Int(i) => i.to_string(),
            calamine::Data::Bool(b) => b.to_string(),
            calamine::Data::DateTime(dt) => dt.to_string(),
            calamine::Data::DateTimeIso(dt) => dt.clone(),
            calamine::Data::DurationIso(d) => d.clone(),
            calamine::Data::Error(_) => "#ERROR".to_string(),
        }
    }

    fn infer_data_types(
        &self,
        headers: &[String],
        rows: &[Vec<serde_json::Value>],
    ) -> Vec<String> {
        headers
            .iter()
            .enumerate()
            .map(|(col_idx, _)| {
                let mut has_int = false;
                let mut has_float = false;
                let mut has_bool = false;
                let mut has_string = false;
                let mut has_null = false;

                for row in rows.iter().take(100) {
                    if let Some(value) = row.get(col_idx) {
                        match value {
                            serde_json::Value::Null => has_null = true,
                            serde_json::Value::Bool(_) => has_bool = true,
                            serde_json::Value::Number(n) => {
                                if n.is_i64() {
                                    has_int = true;
                                } else {
                                    has_float = true;
                                }
                            }
                            serde_json::Value::String(_) => has_string = true,
                            _ => has_string = true,
                        }
                    }
                }

                if has_string {
                    "TEXT".to_string()
                } else if has_float {
                    "FLOAT".to_string()
                } else if has_int {
                    "INTEGER".to_string()
                } else if has_bool {
                    "BOOLEAN".to_string()
                } else {
                    "TEXT".to_string()
                }
            })
            .collect()
    }
}

// Helper function to detect file type from extension
pub fn detect_file_type(file_path: &str) -> Result<&'static str> {
    let path = Path::new(file_path);
    let extension = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    match extension.as_str() {
        "csv" => Ok("csv"),
        "tsv" => Ok("csv"), // TSV is handled as CSV with tab delimiter
        "txt" => Ok("csv"), // Text files might be CSV
        "xlsx" => Ok("excel"),
        "xls" => Ok("excel"),
        "mdb" => Ok("access"),
        "accdb" => Ok("access"),
        _ => Err(anyhow!("Unknown file type: {}", extension)),
    }
}

// Helper function to get file information
pub fn get_file_info(file_path: &str) -> Result<HashMap<String, String>> {
    let path = Path::new(file_path);
    let metadata = std::fs::metadata(file_path)?;

    let mut info = HashMap::new();
    info.insert("path".to_string(), file_path.to_string());
    info.insert(
        "name".to_string(),
        path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string(),
    );
    info.insert(
        "extension".to_string(),
        path.extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_string(),
    );
    info.insert("size_bytes".to_string(), metadata.len().to_string());
    info.insert(
        "modified".to_string(),
        metadata
            .modified()?
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
            .to_string(),
    );

    Ok(info)
}