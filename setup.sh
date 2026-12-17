#!/bin/bash

# Data Connector App Setup Script
# This script sets up the Tauri application for connecting documents to databases

set -e

echo "=========================================="
echo "Data Connector App - Setup Script"
echo "=========================================="
echo ""

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Check if running in correct directory
if [ ! -f "package.json" ]; then
    echo -e "${RED}Error: Please run this script from the project root directory${NC}"
    exit 1
fi

# Function to check if command exists
command_exists() {
    command -v "$1" >/dev/null 2>&1
}

# Check prerequisites
echo "Checking prerequisites..."

if ! command_exists node; then
    echo -e "${RED}Error: Node.js is not installed${NC}"
    echo "Please install Node.js 18+ from https://nodejs.org/"
    exit 1
fi

if ! command_exists cargo; then
    echo -e "${RED}Error: Rust is not installed${NC}"
    echo "Please install Rust from https://www.rust-lang.org/tools/install"
    exit 1
fi

NODE_VERSION=$(node --version | cut -d'v' -f2 | cut -d'.' -f1)
if [ "$NODE_VERSION" -lt 18 ]; then
    echo -e "${RED}Error: Node.js version 18+ required (found $(node --version))${NC}"
    exit 1
fi

echo -e "${GREEN}✓ Prerequisites check passed${NC}"
echo ""

# Install Tauri CLI if not present
if ! command_exists tauri; then
    echo "Installing Tauri CLI..."
    cargo install tauri-cli
fi

# Install Node.js dependencies
echo "Installing Node.js dependencies..."
npm install

# Install additional frontend dependencies
echo "Installing additional frontend dependencies..."
npm install @radix-ui/react-select @radix-ui/react-tabs @radix-ui/react-dialog @radix-ui/react-label @radix-ui/react-toast @radix-ui/react-progress class-variance-authority clsx tailwind-merge lucide-react

# Install dev dependencies
echo "Installing dev dependencies..."
npm install -D tailwindcss postcss autoprefixer @types/node

# Initialize Tailwind CSS if not already initialized
if [ ! -f "tailwind.config.js" ]; then
    echo "Initializing Tailwind CSS..."
    npx tailwindcss init -p
fi

echo ""
echo -e "${GREEN}==========================================${NC}"
echo -e "${GREEN}Setup completed successfully!${NC}"
echo -e "${GREEN}==========================================${NC}"
echo ""
echo "To start the application in development mode, run:"
echo "  npm run tauri dev"
echo ""
echo "To build for production, run:"
echo "  npm run tauri build"
echo ""
echo "For more information, see README.md"
