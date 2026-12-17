use crate::models::*;
use anyhow::{anyhow, Result};
use sqlx::{any::AnyPoolOptions, Column, Row, TypeInfo};
use std::collections::HashMap;
use std::fs::File;
use std::path::Path;
use std::time::{Duration, Instant};
use url::Url;
use chrono::Utc;
use uuid::Uuid;

pub struct DatabaseManager {
    connections: HashMap<String, DatabaseConfig>,
    mapping_templates: HashMap<String, FieldMapping>,
}

impl DatabaseManager {
    pub fn new() -> Self {
        Self {
            connections: HashMap::new(),
            mapping_templates: HashMap::new(),
        }
    }

    pub fn save_connection(&mut self, name: String, config: DatabaseConfig) -> Result<()> {
        self.connections.insert(name, config);
        Ok(())
    }

    pub fn get_connections(&self) -> Result<Vec<SavedConnection>> {
        Ok(self
            .connections
            .iter()
            .map(|(name, config)| SavedConnection {
                name: name.clone(),
                config: config.clone(),
                last_used: None,
            })
            .collect())
    }

    pub fn delete_connection(&mut self, name: &str) -> Result<()> {
        self.connections.remove(name);
        Ok(())
    }

    pub fn save_mapping_template(&self, _name: &str, _mapping: FieldMapping) -> Result<()> {
        // In a real implementation, this would persist to disk
        Ok(())
    }

    pub fn get_mapping_templates(&self) -> Result<Vec<MappingTemplate>> {
        // In a real implementation, this would load from disk
        Ok(vec![])
    }
}

pub struct DatabaseConnection {
    db_type: DatabaseType,
    pool: Option<sqlx::AnyPool>,
    connection_string: String,
}

impl DatabaseConnection {
    fn quote_identifier(&self, identifier: &str) -> String {
        match self.db_type {
            DatabaseType::PostgreSQL | DatabaseType::SQLite => format!("\"{}\"", identifier),
            DatabaseType::MySQL => format!("`{}`", identifier),
            DatabaseType::SqlServer => format!("[{}]", identifier),
            _ => identifier.to_string(),
        }
    }

    fn get_placeholder(&self, index: usize) -> String {
        match self.db_type {
            DatabaseType::PostgreSQL => format!("${}", index + 1),
            DatabaseType::MySQL | DatabaseType::SQLite => "?".to_string(),
            DatabaseType::SqlServer => format!("@p{}", index + 1),
            _ => "?".to_string(),
        }
    }

    pub async fn get_tables(&mut self) -> Result<Vec<String>> {
        if let Some(pool) = &self.pool {
            let query = match self.db_type {
                DatabaseType::PostgreSQL => {
                    "SELECT table_name::text FROM information_schema.tables WHERE table_schema = 'public'"
                }
                DatabaseType::MySQL => "SHOW TABLES",
                DatabaseType::SQLite => {
                    "SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%'"
                }
                DatabaseType::SqlServer => {
                    "SELECT TABLE_NAME FROM INFORMATION_SCHEMA.TABLES WHERE TABLE_TYPE = 'BASE TABLE'"
                }
                _ => return Err(anyhow!("Unsupported database type for listing tables")),
            };

            let rows = sqlx::query(query).fetch_all(pool).await?;
            let tables: Vec<String> = rows
                .iter()
                .map(|row| row.try_get::<String, _>(0).unwrap_or_default())
                .collect();
            Ok(tables)
        } else {
            Err(anyhow!("No active database pool"))
        }
    }

    pub async fn get_columns(&mut self, table_name: &str) -> Result<Vec<ColumnInfo>> {
        if let Some(pool) = &self.pool {
            let query = match self.db_type {
                DatabaseType::PostgreSQL => format!(
                    "SELECT column_name::text, data_type::text, is_nullable::text 
                     FROM information_schema.columns 
                     WHERE table_name = '{}'",
                    table_name
                ),
                DatabaseType::MySQL => format!(
                    "SELECT COLUMN_NAME, DATA_TYPE, IS_NULLABLE 
                     FROM INFORMATION_SCHEMA.COLUMNS 
                     WHERE TABLE_NAME = '{}'",
                    table_name
                ),
                DatabaseType::SQLite => format!(
                    "PRAGMA table_info({})",
                    table_name
                ),
                DatabaseType::SqlServer => format!(
                    "SELECT COLUMN_NAME, DATA_TYPE, IS_NULLABLE 
                     FROM INFORMATION_SCHEMA.COLUMNS 
                     WHERE TABLE_NAME = '{}'",
                    table_name
                ),
                _ => return Err(anyhow!("Unsupported database type for getting columns")),
            };

            let rows = sqlx::query(&query).fetch_all(pool).await?;
            let columns: Vec<ColumnInfo> = rows
                .iter()
                .map(|row| {
                    let name = row.try_get::<String, _>(0).unwrap_or_default();
                    let data_type = row.try_get::<String, _>(1).unwrap_or_default();
                    let nullable_str = row.try_get::<String, _>(2).unwrap_or_else(|_| "YES".to_string());
                    
                    ColumnInfo {
                        name,
                        data_type,
                        nullable: nullable_str.to_uppercase() == "YES" || nullable_str == "1",
                        max_length: None,
                        is_primary_key: false,
                    }
                })
                .collect();
            Ok(columns)
        } else {
            Err(anyhow!("No active database pool"))
        }
    }

    pub async fn execute_query(&mut self, query: &str) -> Result<QueryResult> {
        if let Some(pool) = &self.pool {
            let start = Instant::now();
            let rows = sqlx::query(query).fetch_all(pool).await?;
            let execution_time_ms = start.elapsed().as_millis() as u64;

            if rows.is_empty() {
                return Ok(QueryResult {
                    columns: vec![],
                    rows: vec![],
                    row_count: 0,
                    execution_time_ms,
                });
            }

            let columns: Vec<String> = rows[0]
                .columns()
                .iter()
                .map(|col| col.name().to_string())
                .collect();

            let mut result_rows: Vec<Vec<serde_json::Value>> = Vec::new();
            for row in &rows {
                let mut row_values: Vec<serde_json::Value> = Vec::new();
                for (i, _) in columns.iter().enumerate() {
                    let value: serde_json::Value = match row.try_get::<String, _>(i) {
                        Ok(v) => serde_json::Value::String(v),
                        Err(_) => match row.try_get::<i64, _>(i) {
                            Ok(v) => serde_json::Value::Number(v.into()),
                            Err(_) => match row.try_get::<f64, _>(i) {
                                Ok(v) => serde_json::Value::Number(
                                    serde_json::Number::from_f64(v).unwrap_or(0.into()),
                                ),
                                Err(_) => match row.try_get::<bool, _>(i) {
                                    Ok(v) => serde_json::Value::Bool(v),
                                    Err(_) => serde_json::Value::Null,
                                },
                            },
                        },
                    };
                    row_values.push(value);
                }
                result_rows.push(row_values);
            }

            let row_count = result_rows.len();
            Ok(QueryResult {
                columns,
                rows: result_rows,
                row_count,
                execution_time_ms,
            })
        } else {
            Err(anyhow!("No active database pool"))
        }
    }

    pub async fn export_to_file(
        &mut self,
        query: &str,
        file_path: &str,
        file_type: &str,
    ) -> Result<ExportResult> {
        let start = Instant::now();
        let query_result = self.execute_query(query).await?;

        let path = Path::new(file_path);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        match file_type.to_lowercase().as_str() {
            "csv" => {
                let file = File::create(file_path)?;
                let mut wtr = csv::Writer::from_writer(file);

                // Write headers
                wtr.write_record(&query_result.columns)?;

                // Write rows
                for row in query_result.rows {
                    let record: Vec<String> = row
                        .iter()
                        .map(|v| match v {
                            serde_json::Value::Null => "".to_string(),
                            serde_json::Value::String(s) => s.clone(),
                            _ => v.to_string(),
                        })
                        .collect();
                    wtr.write_record(&record)?;
                }
                wtr.flush()?;
            }
            "json" => {
                let file = File::create(file_path)?;
                serde_json::to_writer_pretty(file, &query_result.rows)?;
            }
            _ => return Err(anyhow!("Unsupported export file type: {}", file_type)),
        }

        let execution_time_ms = start.elapsed().as_millis() as u64;
        Ok(ExportResult {
            success: true,
            file_path: file_path.to_string(),
            rows_exported: query_result.row_count,
            execution_time_ms,
        })
    }

    pub async fn import_data(
        &mut self,
        data: ParsedData,
        table_name: &str,
        mapping: FieldMapping,
        options: ImportOptions,
    ) -> Result<ImportResult> {
        if let Some(pool) = &self.pool {
            let start = Instant::now();
            let mut rows_imported = 0;
            let mut rows_failed = 0;
            let mut errors: Vec<String> = Vec::new();

            let _batch_size = options.batch_size.unwrap_or(1000);
            
            // Build the INSERT query based on mapping in a consistent order
            let mapped_fields: Vec<(&String, &String)> = mapping.mappings.iter().collect();
            
            let quoted_table = self.quote_identifier(table_name);
            let target_columns: Vec<String> = mapped_fields
                .iter()
                .map(|(_, target)| self.quote_identifier(target))
                .collect();
            
            let columns_str = target_columns.join(", ");
            let placeholders: Vec<String> = (0..target_columns.len())
                .map(|i| self.get_placeholder(i))
                .collect();
            let placeholders_str = placeholders.join(", ");
            
            let insert_query = format!(
                "INSERT INTO {} ({}) VALUES ({})",
                quoted_table, columns_str, placeholders_str
            );

            // Process rows in batches
            for (row_idx, row) in data.rows.iter().enumerate() {
                if options.skip_header && row_idx == 0 {
                    continue;
                }

                // Map source values to target columns in the same order
                let mut values: Vec<serde_json::Value> = Vec::new();
                for (source_field, _) in &mapped_fields {
                    if let Some(source_idx) = data.columns.iter().position(|c| c == *source_field) {
                        if let Some(value) = row.get(source_idx) {
                            values.push(value.clone());
                        } else {
                            values.push(serde_json::Value::Null);
                        }
                    } else {
                        values.push(serde_json::Value::Null);
                    }
                }

                // Execute insert
                let mut query = sqlx::query(&insert_query);
                for value in &values {
                    query = match value {
                        serde_json::Value::String(s) => query.bind(s.clone()),
                        serde_json::Value::Number(n) => {
                            if let Some(i) = n.as_i64() {
                                query.bind(i)
                            } else if let Some(f) = n.as_f64() {
                                query.bind(f)
                            } else {
                                query.bind::<Option<String>>(None)
                            }
                        }
                        serde_json::Value::Bool(b) => query.bind(*b),
                        serde_json::Value::Null => query.bind::<Option<String>>(None),
                        _ => query.bind(value.to_string()),
                    };
                }

                match query.execute(pool).await {
                    Ok(_) => rows_imported += 1,
                    Err(e) => {
                        rows_failed += 1;
                        let err_msg = format!("Row {}: {}", row_idx, e);
                        if options.continue_on_error {
                            errors.push(err_msg);
                        } else {
                            return Err(anyhow!("Import failed at row {}: {}. Full error: {}", row_idx, e, e));
                        }
                    }
                }
            }

            Ok(ImportResult {
                success: rows_failed == 0 || options.continue_on_error,
                rows_imported,
                rows_skipped: 0,
                rows_failed,
                errors,
                execution_time_ms: start.elapsed().as_millis() as u64,
            })
        } else {
            Err(anyhow!("No active database pool"))
        }
    }

    pub async fn execute_workflow(
        &mut self,
        workflow: Workflow,
        options: WorkflowExecutionOptions,
    ) -> Result<WorkflowExecution> {
        let pool = self.pool.as_ref().ok_or_else(|| anyhow!("No active database pool"))?;
        let start = Instant::now();
        let execution_id = Uuid::new_v4().to_string();
        
        let mut step_results = Vec::new();
        let mut global_context: HashMap<String, serde_json::Value> = HashMap::new();
        
        // Initialize results for each step
        for step in &workflow.steps {
            step_results.push(StepResult {
                step_id: step.id.clone(),
                status: ExecutionStatus::Pending,
                records_processed: 0,
                records_inserted: 0,
                records_updated: 0,
                records_skipped: 0,
                errors: Vec::new(),
                execution_time_ms: 0,
                generated_ids: HashMap::new(),
            });
        }

        // Process row by row for simple dependency handling
        for (row_idx, row) in workflow.source_data.rows.iter().enumerate() {
            let mut row_context: HashMap<String, serde_json::Value> = HashMap::new();
            
            // Populate row context from source data
            for (col_idx, col_name) in workflow.source_data.columns.iter().enumerate() {
                if let Some(val) = row.get(col_idx) {
                    row_context.insert(format!("file.{}", col_name), val.clone());
                    // Also support direct name for convenience
                    row_context.insert(col_name.clone(), val.clone());
                }
            }

            for (step_idx, step) in workflow.steps.iter().enumerate() {
                let step_start = Instant::now();
                let result = &mut step_results[step_idx];
                result.status = ExecutionStatus::Running;
                result.records_processed += 1;

                // Build query
                let quoted_table = self.quote_identifier(&step.table_name);
                let mut target_cols = Vec::new();
                let mut values = Vec::new();

                for (source_key, target_col) in &step.field_mappings {
                    let value = if source_key.starts_with('$') {
                        // Handle reference: $step_id.column_name or $step_id.last_id
                        let parts: Vec<&str> = source_key[1..].split('.').collect();
                        if parts.len() >= 2 {
                            let ref_step_id = parts[0];
                            let ref_key = parts[1];
                            row_context.get(&format!("step_{}.{}", ref_step_id, ref_key))
                                .cloned()
                                .unwrap_or(serde_json::Value::Null)
                        } else {
                            serde_json::Value::Null
                        }
                    } else {
                        // Handle file column
                        row_context.get(source_key)
                            .cloned()
                            .unwrap_or(serde_json::Value::Null)
                    };

                    target_cols.push(self.quote_identifier(target_col));
                    values.push(value);
                }

                if target_cols.is_empty() {
                    continue;
                }

                let placeholders: Vec<String> = (0..target_cols.len())
                    .map(|i| self.get_placeholder(i))
                    .collect();
                
                let insert_query = format!(
                    "INSERT INTO {} ({}) VALUES ({})",
                    quoted_table,
                    target_cols.join(", "),
                    placeholders.join(", ")
                );

                let mut query = sqlx::query(&insert_query);
                for val in &values {
                    query = match val {
                        serde_json::Value::String(s) => query.bind(s),
                        serde_json::Value::Number(n) => {
                            if let Some(i) = n.as_i64() { query.bind(i) }
                            else { query.bind(n.as_f64().unwrap_or(0.0)) }
                        }
                        serde_json::Value::Bool(b) => query.bind(b),
                        _ => query.bind(val.to_string()),
                    };
                }

                match query.execute(pool).await {
                    Ok(query_result) => {
                        result.records_inserted += 1;
                        
                        // Try to get generated ID if possible
                        // Note: Postgres requires RETURNING which we haven't implemented here yet
                        // but for SQLite/MySQL we can use last_insert_id
                        let last_id = query_result.last_insert_id();
                        if let Some(id) = last_id {
                            if id > 0 {
                                row_context.insert(format!("step_{}.last_id", step.id), serde_json::Value::Number(id.into()));
                                // Also store it for the final result
                                result.generated_ids.entry("last_id".to_string())
                                    .or_insert_with(Vec::new)
                                    .push(id);
                            }
                        }
                    }
                    Err(e) => {
                        result.errors.push(format!("Row {}: {}", row_idx, e));
                        if !options.continue_on_error {
                            result.status = ExecutionStatus::Failed;
                            return Err(anyhow!("Workflow failed at step {}: {}", step.id, e));
                        }
                    }
                }
                
                result.execution_time_ms += step_start.elapsed().as_millis() as u64;
                result.status = ExecutionStatus::Completed;
            }
        }

        Ok(WorkflowExecution {
            workflow_id: workflow.id,
            execution_id,
            status: ExecutionStatus::Completed,
            started_at: Utc::now().to_rfc3339(),
            completed_at: Some(Utc::now().to_rfc3339()),
            step_results,
            global_context,
        })
    }
}

pub async fn test_connection(config: DatabaseConfig) -> Result<ConnectionTestResult> {
    println!("RUST DEBUG: Starting test_connection for {}", config.db_type.display_name());
    let connection_string = build_connection_string(&config)?;
    println!("RUST DEBUG: Connection string built (hidden for security)");
    
    match config.db_type {
        DatabaseType::PostgreSQL | DatabaseType::MySQL => {
            println!("RUST DEBUG: Attempting Postgres/MySQL connection...");
            match AnyPoolOptions::new()
                .acquire_timeout(Duration::from_secs(5))
                .connect(&connection_string)
                .await 
            {
                Ok(pool) => {
                    println!("RUST DEBUG: Pool connected. Fetching version...");
                    let row: (String,) = sqlx::query_as("SELECT version()")
                        .fetch_one(&pool)
                        .await?;
                    println!("RUST DEBUG: Success! Version: {}", row.0);
                    Ok(ConnectionTestResult {
                        success: true,
                        message: "Connection successful".to_string(),
                        server_version: Some(row.0),
                    })
                }
                Err(e) => {
                    println!("RUST DEBUG: Connection failed: {}", e);
                    Ok(ConnectionTestResult {
                        success: false,
                        message: format!("Connection failed: {}", e),
                        server_version: None,
                    })
                },
            }
        }
        DatabaseType::SQLite => {
            match AnyPoolOptions::new()
                .acquire_timeout(Duration::from_secs(5))
                .connect(&connection_string)
                .await 
            {
                Ok(pool) => {
                    let row: (String,) = sqlx::query_as("SELECT sqlite_version()")
                        .fetch_one(&pool)
                        .await?;
                    Ok(ConnectionTestResult {
                        success: true,
                        message: "Connection successful".to_string(),
                        server_version: Some(row.0),
                    })
                }
                Err(e) => Ok(ConnectionTestResult {
                    success: false,
                    message: format!("Connection failed: {}", e),
                    server_version: None,
                }),
            }
        }
        DatabaseType::SqlServer => {
            // For SQL Server, we would use tiberius
            Ok(ConnectionTestResult {
                success: true,
                message: "SQL Server connection test (placeholder)".to_string(),
                server_version: None,
            })
        }
        DatabaseType::Access => {
            // For Access, we would use ODBC
            Ok(ConnectionTestResult {
                success: true,
                message: "Access connection test (placeholder)".to_string(),
                server_version: None,
            })
        }
        _ => Ok(ConnectionTestResult {
            success: false,
            message: "Unsupported database type".to_string(),
            server_version: None,
        }),
    }
}

pub async fn connect(config: DatabaseConfig) -> Result<DatabaseConnection> {
    let connection_string = build_connection_string(&config)?;
    
    let pool = match config.db_type {
        DatabaseType::PostgreSQL | DatabaseType::MySQL | DatabaseType::SQLite => {
            Some(
                AnyPoolOptions::new()
                    .acquire_timeout(Duration::from_secs(5))
                    .connect(&connection_string)
                    .await?
            )
        }
        _ => None,
    };

    Ok(DatabaseConnection {
        db_type: config.db_type,
        pool,
        connection_string,
    })
}

fn build_connection_string(config: &DatabaseConfig) -> Result<String> {
    if let Some(conn_str) = &config.connection_string {
        if !conn_str.trim().is_empty() {
            return Ok(conn_str.clone());
        }
    }

    let conn_str = match config.db_type {

        DatabaseType::PostgreSQL => {

            let mut url = Url::parse("postgres://localhost")?;

            url.set_username(&config.username)

                .map_err(|_| anyhow!("Invalid username"))?;

            url.set_password(Some(&config.password))

                .map_err(|_| anyhow!("Invalid password"))?;

            url.set_host(Some(&config.host))

                .map_err(|_| anyhow!("Invalid host"))?;

            url.set_port(Some(config.port.unwrap_or(5432)))

                .map_err(|_| anyhow!("Invalid port"))?;

            url.set_path(&config.database);

            url.to_string()

        }

        DatabaseType::MySQL => {

            let mut url = Url::parse("mysql://localhost")?;

            url.set_username(&config.username)

                .map_err(|_| anyhow!("Invalid username"))?;

            url.set_password(Some(&config.password))

                .map_err(|_| anyhow!("Invalid password"))?;

            url.set_host(Some(&config.host))

                .map_err(|_| anyhow!("Invalid host"))?;

            url.set_port(Some(config.port.unwrap_or(3306)))

                .map_err(|_| anyhow!("Invalid port"))?;

            url.set_path(&config.database);

            url.to_string()

        }

        DatabaseType::SQLite => {

            format!("sqlite:{}", config.database)

        }

        DatabaseType::SqlServer => {

            format!(

                "server={};user={};password={};database={};TrustServerCertificate=true",

                config.host, config.username, config.password, config.database

            )

        }

        DatabaseType::Access => {

            format!(

                "Driver={{Microsoft Access Driver (*.mdb, *.accdb)}};Dbq={};Uid={};Pwd={};",

                config.database, config.username, config.password

            )

        }

        _ => return Err(anyhow!("Unsupported database type")),

    };



    Ok(conn_str)

}
// ==================== SCHEMA ANALYSIS ====================

impl DatabaseConnection {
    pub async fn analyze_schema(&mut self) -> Result<DatabaseSchema> {
        let table_names = self.get_tables().await?;
        let mut tables = Vec::new();
        let mut relationships = Vec::new();

        for table_name in &table_names {
            let table_info = self.get_table_info(table_name).await?;
            tables.push(table_info);
        }

        // Analyze relationships based on foreign keys
        for table in &tables {
            for fk in &table.foreign_keys {
                let relationship = TableRelationship {
                    from_table: table.name.clone(),
                    to_table: fk.references_table.clone(),
                    from_column: fk.column.clone(),
                    to_column: fk.references_column.clone(),
                    relationship_type: RelationshipType::ManyToOne, // Default, can be enhanced
                };
                relationships.push(relationship);
            }
        }

        Ok(DatabaseSchema {
            tables,
            relationships,
        })
    }

    pub async fn get_table_info(&mut self, table_name: &str) -> Result<TableInfo> {
        let columns = self.get_columns(table_name).await?;
        let primary_keys = self.get_primary_keys(table_name).await?;
        let foreign_keys = self.get_foreign_keys(table_name).await?;

        Ok(TableInfo {
            name: table_name.to_string(),
            columns,
            primary_keys,
            foreign_keys,
        })
    }

    pub async fn get_primary_keys(&mut self, table_name: &str) -> Result<Vec<String>> {
        if let Some(pool) = &self.pool {
            let query = match self.db_type {
                DatabaseType::PostgreSQL => format!(
                    "SELECT column_name::text 
                     FROM information_schema.table_constraints tc
                     JOIN information_schema.key_column_usage kcu 
                     ON tc.constraint_name = kcu.constraint_name
                     WHERE tc.table_name = '{}' AND tc.constraint_type = 'PRIMARY KEY'",
                    table_name
                ),
                DatabaseType::MySQL => format!(
                    "SELECT COLUMN_NAME 
                     FROM INFORMATION_SCHEMA.KEY_COLUMN_USAGE 
                     WHERE TABLE_NAME = '{}' AND CONSTRAINT_NAME = 'PRIMARY'",
                    table_name
                ),
                DatabaseType::SQLite => format!(
                    "SELECT name FROM pragma_table_info('{}') WHERE pk = 1",
                    table_name
                ),
                DatabaseType::SqlServer => format!(
                    "SELECT COLUMN_NAME 
                     FROM INFORMATION_SCHEMA.KEY_COLUMN_USAGE 
                     WHERE TABLE_NAME = '{}' AND CONSTRAINT_NAME LIKE 'PK_%'",
                    table_name
                ),
                _ => return Ok(Vec::new()),
            };

            let rows = sqlx::query(&query).fetch_all(pool).await?;
            let primary_keys: Vec<String> = rows
                .iter()
                .map(|row| row.try_get::<String, _>(0).unwrap_or_default())
                .collect();
            Ok(primary_keys)
        } else {
            Err(anyhow!("No active database pool"))
        }
    }

    pub async fn get_foreign_keys(&mut self, table_name: &str) -> Result<Vec<ForeignKeyInfo>> {
        if let Some(pool) = &self.pool {
            let query = match self.db_type {
                DatabaseType::PostgreSQL => format!(
                    "SELECT
                        kcu.column_name::text,
                        ccu.table_name::text AS references_table,
                        ccu.column_name::text AS references_column
                     FROM information_schema.table_constraints AS tc
                     JOIN information_schema.key_column_usage AS kcu
                     ON tc.constraint_name = kcu.constraint_name
                     JOIN information_schema.constraint_column_usage AS ccu
                     ON ccu.constraint_name = tc.constraint_name
                     WHERE tc.constraint_type = 'FOREIGN KEY' 
                     AND tc.table_name = '{}'",
                    table_name
                ),
                DatabaseType::MySQL => format!(
                    "SELECT
                        COLUMN_NAME,
                        REFERENCED_TABLE_NAME,
                        REFERENCED_COLUMN_NAME
                     FROM INFORMATION_SCHEMA.KEY_COLUMN_USAGE
                     WHERE TABLE_NAME = '{}' 
                     AND REFERENCED_TABLE_NAME IS NOT NULL",
                    table_name
                ),
                DatabaseType::SQLite => format!(
                    "SELECT 
                        m.from_col,
                        m.to_table,
                        m.to_col 
                     FROM pragma_foreign_key_list('{}') m",
                    table_name
                ),
                DatabaseType::SqlServer => format!(
                    "SELECT
                        fk.name,
                        cl.name AS column_name,
                        rt.name AS references_table,
                        cr.name AS references_column
                     FROM sys.foreign_keys fk
                     INNER JOIN sys.foreign_key_columns fkc ON fk.object_id = fkc.constraint_object_id
                     INNER JOIN sys.tables cl ON fkc.parent_object_id = cl.object_id
                     INNER JOIN sys.tables rt ON fkc.referenced_object_id = rt.object_id
                     INNER JOIN sys.columns cr ON fkc.referenced_object_id = cr.object_id AND fkc.referenced_column_id = cr.column_id
                     WHERE cl.name = '{}'",
                    table_name
                ),
                _ => return Ok(Vec::new()),
            };

            let rows = sqlx::query(&query).fetch_all(pool).await?;
            let foreign_keys: Vec<ForeignKeyInfo> = rows
                .iter()
                .map(|row| {
                    let column = row.try_get::<String, _>(0).unwrap_or_default();
                    let references_table = row.try_get::<String, _>(1).unwrap_or_default();
                    let references_column = row.try_get::<String, _>(2).unwrap_or_default();
                    
                    ForeignKeyInfo {
                        column,
                        references_table,
                        references_column,
                        on_delete: None,
                        on_update: None,
                    }
                })
                .collect();
            Ok(foreign_keys)
        } else {
            Err(anyhow!("No active database pool"))
        }
    }

    pub async fn suggest_workflow_steps(&mut self, data: &ParsedData) -> Result<Vec<WorkflowStep>> {
        let schema = self.analyze_schema().await?;
        let mut suggested_steps = Vec::new();

        // Simple suggestion algorithm - can be enhanced with ML
        for table in &schema.tables {
            let mut field_mappings = HashMap::new();
            
            // Auto-map fields based on name similarity
            for source_col in &data.columns {
                for target_col in &table.columns {
                    if source_col.to_lowercase() == target_col.name.to_lowercase() ||
                       source_col.to_lowercase().contains(&table.name.to_lowercase()) {
                        field_mappings.insert(source_col.clone(), target_col.name.clone());
                    }
                }
            }

            if !field_mappings.is_empty() {
                let step = WorkflowStep {
                    id: format!("step_{}", suggested_steps.len()),
                    step_type: WorkflowStepType::Create,
                    table_name: table.name.clone(),
                    field_mappings,
                    depends_on: Vec::new(),
                    conditions: None,
                    data_transformations: None,
                };
                suggested_steps.push(step);
            }
        }

        Ok(suggested_steps)
    }
}
