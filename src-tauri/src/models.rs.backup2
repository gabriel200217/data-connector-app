use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ==================== DATABASE MODELS ====================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    pub db_type: DatabaseType,
    pub host: String,
    pub port: Option<u16>,
    pub database: String,
    pub username: String,
    pub password: String,
    pub use_ssl: Option<bool>,
    pub connection_string: Option<String>,
    pub additional_params: Option<HashMap<String, String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DatabaseType {
    PostgreSQL,
    MySQL,
    SQLite,
    SqlServer,
    Oracle,
    MongoDB,
    Access,
}

impl DatabaseType {
    pub fn default_port(&self) -> u16 {
        match self {
            DatabaseType::PostgreSQL => 5432,
            DatabaseType::MySQL => 3306,
            DatabaseType::SqlServer => 1433,
            DatabaseType::Oracle => 1521,
            DatabaseType::MongoDB => 27017,
            _ => 0,
        }
    }
    
    pub fn display_name(&self) -> &'static str {
        match self {
            DatabaseType::PostgreSQL => "PostgreSQL",
            DatabaseType::MySQL => "MySQL",
            DatabaseType::SQLite => "SQLite",
            DatabaseType::SqlServer => "SQL Server",
            DatabaseType::Oracle => "Oracle",
            DatabaseType::MongoDB => "MongoDB",
            DatabaseType::Access => "Microsoft Access",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedConnection {
    pub name: String,
    pub config: DatabaseConfig,
    pub last_used: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionTestResult {
    pub success: bool,
    pub message: String,
    pub server_version: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionStatus {
    pub connected: bool,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColumnInfo {
    pub name: String,
    pub data_type: String,
    pub nullable: bool,
    pub max_length: Option<i32>,
    pub is_primary_key: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryResult {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<serde_json::Value>>,
    pub row_count: usize,
    pub execution_time_ms: u64,
}

// ==================== FILE MODELS ====================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilePreview {
    pub file_path: String,
    pub file_type: String,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
    pub total_rows: usize,
    pub preview_rows: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedData {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<serde_json::Value>>,
    pub row_count: usize,
    pub data_types: Vec<String>,
}

// ==================== MAPPING MODELS ====================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FieldMapping {
    pub table_name: String,
    pub source_fields: Vec<String>,
    pub target_fields: Vec<ColumnInfo>,
    pub mappings: HashMap<String, String>, // source_field -> target_field
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MappingTemplate {
    pub name: String,
    pub mapping: FieldMapping,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportOptions {
    pub skip_header: bool,
    pub batch_size: Option<usize>,
    pub on_duplicate: DuplicateAction,
    pub validate_data: bool,
    pub continue_on_error: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DuplicateAction {
    Skip,
    Update,
    Replace,
    Abort,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportResult {
    pub success: bool,
    pub rows_imported: usize,
    pub rows_skipped: usize,
    pub rows_failed: usize,
    pub errors: Vec<String>,
    pub execution_time_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportResult {
    pub success: bool,
    pub file_path: String,
    pub rows_exported: usize,
    pub execution_time_ms: u64,
}

// ==================== APPLICATION STATE MODELS ====================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub default_export_path: Option<String>,
    pub default_batch_size: usize,
    pub auto_save_connections: bool,
    pub encrypt_credentials: bool,
    pub theme: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            default_export_path: None,
            default_batch_size: 1000,
            auto_save_connections: true,
            encrypt_credentials: true,
            theme: "system".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataTypeMapping {
    pub source_type: String,
    pub target_type: String,
    pub conversion_function: Option<String>,
}

// ==================== WORKFLOW MODELS ====================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Workflow {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub steps: Vec<WorkflowStep>,
    pub source_data: ParsedData,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowStep {
    pub id: String,
    pub step_type: WorkflowStepType,
    pub table_name: String,
    pub field_mappings: HashMap<String, String>, // source_field -> target_field
    pub depends_on: Vec<String>, // step_ids this step depends on
    pub conditions: Option<StepConditions>,
    pub data_transformations: Option<Vec<DataTransformation>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkflowStepType {
    Create,
    Update,
    Upsert,
    Lookup,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StepConditions {
    pub field_conditions: HashMap<String, ConditionRule>, // field -> rule
    pub custom_sql: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConditionRule {
    pub operator: ComparisonOperator,
    pub value: serde_json::Value,
    pub case_sensitive: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ComparisonOperator {
    Equals,
    NotEquals,
    GreaterThan,
    LessThan,
    GreaterThanOrEqual,
    LessThanOrEqual,
    Contains,
    StartsWith,
    EndsWith,
    IsNull,
    IsNotNull,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataTransformation {
    pub source_field: String,
    pub target_field: String,
    pub transformation_type: TransformationType,
    pub parameters: Option<HashMap<String, serde_json::Value>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransformationType {
    Concatenate,
    Split,
    FormatDate,
    Calculate,
    Lookup,
    Default,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowExecution {
    pub workflow_id: String,
    pub execution_id: String,
    pub status: ExecutionStatus,
    pub started_at: String,
    pub completed_at: Option<String>,
    pub step_results: Vec<StepResult>,
    pub global_context: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionStatus {
    Pending,
    Running,
    Completed,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StepResult {
    pub step_id: String,
    pub status: ExecutionStatus,
    pub records_processed: usize,
    pub records_inserted: usize,
    pub records_updated: usize,
    pub records_skipped: usize,
    pub errors: Vec<String>,
    pub execution_time_ms: u64,
    pub generated_ids: HashMap<String, Vec<i64>>, // field_name -> list of generated IDs
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableRelationship {
    pub from_table: String,
    pub to_table: String,
    pub from_column: String,
    pub to_column: String,
    pub relationship_type: RelationshipType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RelationshipType {
    OneToOne,
    OneToMany,
    ManyToOne,
    ManyToMany,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseSchema {
    pub tables: Vec<TableInfo>,
    pub relationships: Vec<TableRelationship>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableInfo {
    pub name: String,
    pub columns: Vec<ColumnInfo>,
    pub primary_keys: Vec<String>,
    pub foreign_keys: Vec<ForeignKeyInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForeignKeyInfo {
    pub column: String,
    pub references_table: String,
    pub references_column: String,
    pub on_delete: Option<String>,
    pub on_update: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowTemplate {
    pub id: String,
    pub name: String,
    pub description: String,
    pub category: String,
    pub workflow_template: Workflow,
    pub required_tables: Vec<String>,
    pub sample_data_structure: Option<ParsedData>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowExecutionOptions {
    pub batch_size: usize,
    pub transaction_mode: TransactionMode,
    pub continue_on_error: bool,
    pub dry_run: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransactionMode {
    Individual, // Each step in separate transaction
    Workflow,   // Entire workflow in single transaction
    Step,       // Each step in its own transaction
}
