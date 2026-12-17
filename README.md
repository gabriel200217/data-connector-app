# Data Connector App

A Tauri-based desktop application for connecting documents (CSV, Excel, Access) to database tables. Built with Rust (Tauri) and React (TypeScript).

## Features

- **Multi-Database Support**: PostgreSQL, MySQL, SQLite, SQL Server, Oracle, MongoDB, Microsoft Access
- **File Format Support**: CSV, TSV, Excel (.xlsx, .xls), Access (.mdb, .accdb)
- **Visual Field Mapping**: Drag-and-drop interface for mapping source fields to database columns
- **Data Preview**: Preview data before import
- **Batch Import**: Configurable batch sizes for efficient large data imports
- **Connection Management**: Save and manage database connections
- **Secure Credential Storage**: Encrypted storage for database credentials

## Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                     Frontend (React)                        │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────┐  │
│  │  Connection  │  │ File Upload  │  │  Data Mapping    │  │
│  │    Panel     │  │    Panel     │  │     Panel        │  │
│  └──────────────┘  └──────────────┘  └──────────────────┘  │
└─────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────┐
│                    Backend (Tauri/Rust)                     │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────┐  │
│  │   Database   │  │   File       │  │   Security       │  │
│  │   Module     │  │   Parser     │  │   Module         │  │
│  │  (SQLx,      │  │ (CSV, Excel, │  │ (Encryption,     │  │
│  │  Tiberius)   │  │  Access)     │  │  Hashing)        │  │
│  └──────────────┘  └──────────────┘  └──────────────────┘  │
└─────────────────────────────────────────────────────────────┘
```

## Prerequisites

- **Rust** (1.70+): [Install Rust](https://www.rust-lang.org/tools/install)
- **Node.js** (18+): [Install Node.js](https://nodejs.org/)
- **Tauri CLI**: `cargo install tauri-cli`

For database support:
- **PostgreSQL**: `libpq-dev` (Linux) or PostgreSQL installed
- **MySQL**: `libmysqlclient-dev` (Linux) or MySQL installed
- **SQL Server**: No additional dependencies (uses Tiberius)
- **Access**: ODBC drivers for your platform

## Project Structure

```
data-connector-app/
├── src/                          # React frontend
│   ├── components/
│   │   ├── ui/                  # UI components (Button, Input, etc.)
│   │   ├── ConnectionStatus.tsx
│   │   ├── DatabaseConnectionPanel.tsx
│   │   ├── FileUploadPanel.tsx
│   │   ├── DataMappingPanel.tsx
│   │   └── DataTransferPanel.tsx
│   ├── hooks/
│   │   └── use-toast.ts
│   ├── lib/
│   │   └── utils.ts
│   ├── App.tsx
│   ├── main.tsx
│   └── index.css
├── src-tauri/                    # Rust backend
│   ├── src/
│   │   ├── main.rs              # Application entry
│   │   ├── lib.rs               # Tauri commands
│   │   ├── models.rs            # Data structures
│   │   ├── database.rs          # Database connectivity
│   │   ├── file_parser.rs       # File parsing logic
│   │   └── security.rs          # Credential encryption
│   ├── Cargo.toml               # Rust dependencies
│   └── tauri.conf.json          # Tauri configuration
├── package.json                  # Node dependencies
├── vite.config.ts               # Vite configuration
├── tsconfig.json                # TypeScript configuration
└── tailwind.config.js           # Tailwind CSS configuration
```

## Installation

1. **Clone or create the project**:
```bash
mkdir data-connector-app
cd data-connector-app
```

2. **Initialize the project**:
```bash
npm create tauri-app@latest .
# Select: React + TypeScript
```

3. **Install dependencies**:
```bash
# Frontend dependencies
npm install @radix-ui/react-select @radix-ui/react-tabs @radix-ui/react-dialog @radix-ui/react-label @radix-ui/react-toast @radix-ui/react-progress class-variance-authority clsx tailwind-merge lucide-react

# Dev dependencies
npm install -D tailwindcss postcss autoprefixer
npx tailwindcss init -p
```

4. **Build the application**:
```bash
# Development mode
npm run tauri dev

# Production build
npm run tauri build
```

## Configuration

### Database Connection Strings

The app supports various database connection formats:

**PostgreSQL**:
- Host: `localhost`
- Port: `5432`
- Database: `mydb`
- Username/Password authentication

**MySQL**:
- Host: `localhost`
- Port: `3306`
- Database: `mydb`
- Username/Password authentication

**SQLite**:
- File path: `/path/to/database.sqlite`

**SQL Server**:
- Host: `localhost`
- Port: `1433`
- Database: `mydb`
- Windows or SQL authentication

**Microsoft Access**:
- File path: `/path/to/database.accdb`
- May require ODBC configuration

### Environment Variables

Create a `.env` file in the project root:

```env
# Optional: Configure default settings
VITE_DEFAULT_BATCH_SIZE=1000
VITE_AUTO_SAVE_CONNECTIONS=true
VITE_ENCRYPT_CREDENTIALS=true
```

## Usage

### 1. Connect to Database

1. Open the **Connection** tab
2. Select your database type
3. Enter connection details:
   - Host/Server address
   - Port (auto-filled with default)
   - Database name or file path
   - Authentication credentials
4. Click **Test Connection** to verify
5. Click **Connect** to establish connection
6. Optionally save the connection for future use

### 2. Upload File

1. Switch to the **File Upload** tab
2. Click to select a file (CSV, Excel, or Access)
3. Configure parsing options:
   - **CSV**: Set delimiter (default: comma)
   - **CSV**: Check if first row contains headers
4. Preview the data (first 10 rows)
5. Click **Parse & Continue**

### 3. Map Fields

1. In the **Mapping** tab, select target database table
2. View available database columns
3. Map source fields to target columns:
   - Use **Auto-map** to match by name
   - Manually select mappings from dropdowns
   - Leave unmapped fields to skip them
4. Click **Continue** to save mapping

### 4. Import Data

1. Configure import settings:
   - **Batch Size**: Rows per insert batch (default: 1000)
   - **On Duplicate**: Skip, Update, Replace, or Abort
   - **Skip Header**: Skip first row if it's headers
   - **Continue on Error**: Keep importing if some rows fail
2. Click **Start Import**
3. Monitor progress and view results
4. Review any errors that occurred

## Development

### Adding New Database Support

1. Update `DatabaseType` enum in `src-tauri/src/models.rs`
2. Add connection string builder in `src-tauri/src/database.rs`
3. Add driver dependency in `src-tauri/Cargo.toml`
4. Update UI in `src/components/DatabaseConnectionPanel.tsx`

### Adding New File Format Support

1. Add parser function in `src-tauri/src/file_parser.rs`
2. Add file type detection
3. Update UI components for format-specific options
4. Add Tauri command in `src-tauri/src/lib.rs`

## Security

- Credentials are encrypted using AES-256-GCM
- Master password protects all stored credentials
- Argon2id for password hashing
- No plaintext password storage

## Troubleshooting

### Database Connection Issues

**PostgreSQL**:
```bash
# Check if PostgreSQL is running
sudo systemctl status postgresql

# Verify connection
psql -h localhost -U username -d database
```

**MySQL**:
```bash
# Check MySQL status
sudo systemctl status mysql

# Test connection
mysql -h localhost -u username -p
```

**Access Database**:
- Install ODBC drivers: `mdbtools` (Linux) or Microsoft Access Database Engine (Windows)
- Configure ODBC data source

### Build Issues

**Rust compilation errors**:
```bash
# Update Rust
cargo update

# Clean and rebuild
cargo clean
cargo build
```

**Node.js errors**:
```bash
# Clear npm cache
npm cache clean --force

# Reinstall dependencies
rm -rf node_modules package-lock.json
npm install
```

## License

MIT License - See LICENSE file for details

## Contributing

1. Fork the repository
2. Create a feature branch
3. Commit your changes
4. Push to the branch
5. Create a Pull Request

## Support

For issues and feature requests, please use the GitHub issue tracker.
