use std::collections::HashMap;
use std::sync::Mutex;
use tauri::State;
use tokio::sync::Mutex as AsyncMutex;

mod database;
mod file_parser;
mod models;
mod security;

use database::{DatabaseConnection, DatabaseManager};
use file_parser::FileParser;
use models::*;
use security::CredentialManager;

// Application state
pub struct AppState {
    db_manager: Mutex<DatabaseManager>,
    credential_manager: Mutex<CredentialManager>,
    current_connection: AsyncMutex<Option<DatabaseConnection>>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            db_manager: Mutex::new(DatabaseManager::new()),
            credential_manager: Mutex::new(CredentialManager::new()),
            current_connection: AsyncMutex::new(None),
        }
    }
}

// Initialize the Tauri application
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    env_logger::init();
    // Explicitly install default drivers for sqlx::Any
    sqlx::any::install_default_drivers();
    
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .manage(AppState::new())
        .invoke_handler(tauri::generate_handler![
            // Database commands
            test_database_connection,
            save_database_connection,
            get_saved_connections,
            delete_connection,
            connect_to_database,
            disconnect_from_database,
            get_database_tables,
            get_table_columns,
            execute_query,
            
            // File commands
            parse_csv_file,
            parse_excel_file,
            parse_access_file,
            get_file_preview,
            get_file_info,
            
            // Mapping commands
            create_field_mapping,
            save_mapping_template,
            get_mapping_templates,
            
            // Data transfer commands
            import_data_to_table,
            export_data_to_file,
            execute_workflow,
            
            // Connection status
            get_connection_status,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

// ==================== DATABASE COMMANDS ====================

#[tauri::command]
async fn test_database_connection(
    config: DatabaseConfig,
) -> Result<ConnectionTestResult, String> {
    log::info!("Testing connection to {} database", config.db_type.display_name());
    database::test_connection(config).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn save_database_connection(
    state: State<'_, AppState>,
    name: String,
    config: DatabaseConfig,
    save_credentials: bool,
) -> Result<(), String> {
    let mut db_manager = state.db_manager.lock().map_err(|e| e.to_string())?;
    
    if save_credentials {
        let _cred_manager = state.credential_manager.lock().map_err(|e| e.to_string())?;
        // Encrypt and store credentials
    }
    
    db_manager.save_connection(name, config).map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_saved_connections(
    state: State<'_, AppState>,
) -> Result<Vec<SavedConnection>, String> {
    let db_manager = state.db_manager.lock().map_err(|e| e.to_string())?;
    db_manager.get_connections().map_err(|e| e.to_string())
}

#[tauri::command]
async fn delete_connection(
    state: State<'_, AppState>,
    name: String,
) -> Result<(), String> {
    let mut db_manager = state.db_manager.lock().map_err(|e| e.to_string())?;
    db_manager.delete_connection(&name).map_err(|e| e.to_string())
}

#[tauri::command]
async fn connect_to_database(
    state: State<'_, AppState>,
    config: DatabaseConfig,
) -> Result<ConnectionStatus, String> {
    let connection = database::connect(config).await.map_err(|e| e.to_string())?;
    let mut current = state.current_connection.lock().await;
    *current = Some(connection);
    Ok(ConnectionStatus {
        connected: true,
        message: "Connected successfully".to_string(),
    })
}

#[tauri::command]
async fn disconnect_from_database(
    state: State<'_, AppState>,
) -> Result<(), String> {
    let mut current = state.current_connection.lock().await;
    *current = None;
    Ok(())
}

#[tauri::command]
async fn get_database_tables(
    state: State<'_, AppState>,
) -> Result<Vec<String>, String> {
    let mut current = state.current_connection.lock().await;
    if let Some(conn) = current.as_mut() {
        conn.get_tables().await.map_err(|e| e.to_string())
    } else {
        Err("No active database connection".to_string())
    }
}

#[tauri::command]
async fn get_table_columns(
    state: State<'_, AppState>,
    table_name: String,
) -> Result<Vec<ColumnInfo>, String> {
    let mut current = state.current_connection.lock().await;
    if let Some(conn) = current.as_mut() {
        conn.get_columns(&table_name).await.map_err(|e| e.to_string())
    } else {
        Err("No active database connection".to_string())
    }
}

#[tauri::command]
async fn execute_query(
    state: State<'_, AppState>,
    query: String,
) -> Result<QueryResult, String> {
    let mut current = state.current_connection.lock().await;
    if let Some(conn) = current.as_mut() {
        conn.execute_query(&query).await.map_err(|e| e.to_string())
    } else {
        Err("No active database connection".to_string())
    }
}

// ==================== FILE COMMANDS ====================

#[tauri::command]
async fn parse_csv_file(
    file_path: String,
    delimiter: Option<String>,
    has_header: Option<bool>,
) -> Result<ParsedData, String> {
    let parser = FileParser::new();
    parser.parse_csv(&file_path, delimiter, has_header).map_err(|e| e.to_string())
}

#[tauri::command]
async fn parse_excel_file(
    file_path: String,
    sheet_name: Option<String>,
) -> Result<ParsedData, String> {
    let parser = FileParser::new();
    parser.parse_excel(&file_path, sheet_name).map_err(|e| e.to_string())
}

#[tauri::command]
async fn parse_access_file(
    file_path: String,
    table_name: Option<String>,
) -> Result<ParsedData, String> {
    let parser = FileParser::new();
    parser.parse_access(&file_path, table_name).map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_file_preview(
    file_path: String,
    file_type: String,
    max_rows: Option<usize>,
) -> Result<FilePreview, String> {
    let parser = FileParser::new();
    let max_rows = max_rows.unwrap_or(100);
    
    let preview = match file_type.as_str() {
        "csv" => parser.get_csv_preview(&file_path, max_rows).map_err(|e| e.to_string())?,
        "excel" => parser.get_excel_preview(&file_path, max_rows).map_err(|e| e.to_string())?,
        "access" => parser.get_access_preview(&file_path, max_rows).map_err(|e| e.to_string())?,
        _ => return Err("Unsupported file type".to_string()),
    };
    
    Ok(preview)
}

#[tauri::command]
async fn get_file_info(file_path: String) -> Result<HashMap<String, String>, String> {
    file_parser::get_file_info(&file_path).map_err(|e| e.to_string())
}

// ==================== MAPPING COMMANDS ====================

#[tauri::command]
async fn create_field_mapping(
    table_name: String,
    source_fields: Vec<String>,
    target_fields: Vec<ColumnInfo>,
    mappings: HashMap<String, String>,
) -> Result<FieldMapping, String> {
    Ok(FieldMapping {
        table_name,
        source_fields,
        target_fields,
        mappings,
    })
}

#[tauri::command]
async fn save_mapping_template(
    state: State<'_, AppState>,
    name: String,
    mapping: FieldMapping,
) -> Result<(), String> {
    let db_manager = state.db_manager.lock().map_err(|e| e.to_string())?;
    db_manager.save_mapping_template(&name, mapping).map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_mapping_templates(
    state: State<'_, AppState>,
) -> Result<Vec<MappingTemplate>, String> {
    let db_manager = state.db_manager.lock().map_err(|e| e.to_string())?;
    db_manager.get_mapping_templates().map_err(|e| e.to_string())
}

// ==================== DATA TRANSFER COMMANDS ====================

#[tauri::command]
async fn import_data_to_table(
    state: State<'_, AppState>,
    data: ParsedData,
    table_name: String,
    mapping: FieldMapping,
    options: ImportOptions,
) -> Result<ImportResult, String> {
    let mut current = state.current_connection.lock().await;
    if let Some(conn) = current.as_mut() {
        conn.import_data(data, &table_name, mapping, options).await.map_err(|e| e.to_string())
    } else {
        Err("No active database connection".to_string())
    }
}

#[tauri::command]
async fn execute_workflow(
    state: State<'_, AppState>,
    workflow: Workflow,
    options: WorkflowExecutionOptions,
) -> Result<WorkflowExecution, String> {
    let mut current = state.current_connection.lock().await;
    if let Some(conn) = current.as_mut() {
        conn.execute_workflow(workflow, options).await.map_err(|e| e.to_string())
    } else {
        Err("No active database connection".to_string())
    }
}

#[tauri::command]
async fn export_data_to_file(
    state: State<'_, AppState>,
    query: String,
    file_path: String,
    file_type: String,
) -> Result<ExportResult, String> {
    let mut current = state.current_connection.lock().await;
    if let Some(conn) = current.as_mut() {
        conn.export_to_file(&query, &file_path, &file_type).await.map_err(|e| e.to_string())
    } else {
        Err("No active database connection".to_string())
    }
}

// ==================== CONNECTION STATUS ====================

#[tauri::command]
async fn get_connection_status(
    state: State<'_, AppState>,
) -> Result<ConnectionStatus, String> {
    let current = state.current_connection.lock().await;
    Ok(ConnectionStatus {
        connected: current.is_some(),
        message: if current.is_some() {
            "Connected".to_string()
        } else {
            "Not connected".to_string()
        },
    })
}