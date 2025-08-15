# Beglaze Architecture

## Overview

Beglaze is a multi-language window tiling and widget management system for Windows, built with a modular architecture that combines performance and flexibility.

## System Components

### Core Backend (Rust)
- **Location**: `src/`
- **Purpose**: High-performance window management and grid system
- **Key Files**:
  - `main.rs` - Application entry point
  - `windows.rs` - Window enumeration and management
  - `grid.rs` - Grid layout system with positioning logic
  - `hotkeys.rs` - Global hotkey handling
  - `server.rs` - HTTP API server for frontend communication

### Native Integration (C)
- **Location**: `native/`
- **Purpose**: Direct Win32 API access for low-level operations
- **Key Files**:
  - `win32_bridge.c` - Win32 API wrapper functions
  - `Makefile` - Build configuration

### Frontend UI (C#/WPF)
- **Location**: `ui/BeglazeUI/`
- **Purpose**: Native Windows configuration interface
- **Key Files**:
  - `MainWindow.xaml` - Main application window
  - `WidgetCreatorDialog.xaml` - Widget creation interface
  - Modern dark theme with responsive design

### Web Interface (HTML/CSS/JS)
- **Location**: `static/`
- **Purpose**: Browser-based control panel
- **Features**:
  - Real-time system monitoring
  - Grid configuration with live preview
  - Widget management interface

### Widget System (HTML/CSS/JS)
- **Location**: `widgets/`
- **Purpose**: Customizable desktop widgets
- **Built-in Widgets**:
  - Digital Clock with modern styling
  - System Monitor with real-time metrics

### Python Services
- **Location**: `python/`
- **Purpose**: System utilities and monitoring
- **Features**:
  - Performance profiling
  - File watching
  - System information collection

### Configuration (Lua)
- **Location**: `config/`
- **Purpose**: Flexible configuration system
- **Features**:
  - Grid layout definitions
  - Hotkey mappings
  - Widget behavior rules

## Data Flow

1. **Window Detection**: Rust backend enumerates windows via C bridge
2. **Grid Calculation**: Lua configuration determines optimal positioning
3. **User Input**: Hotkeys trigger window movement through global handlers
4. **UI Updates**: Web/C# interfaces communicate via HTTP API
5. **Widget Rendering**: HTML widgets display system information

## API Endpoints

- `GET /api/windows` - List all windows
- `GET /api/grid` - Current grid configuration
- `GET /api/widgets` - Active widgets
- `POST /api/windows/snap` - Snap window to grid
- `POST /api/config` - Update configuration

## Build System

- **PowerShell**: `build.ps1` for Windows
- **Bash**: `build.sh` for WSL/Linux
- **Features**: Clean, release builds, and installation

## Key Features

- **Grid-based Tiling**: No overlapping windows with customizable layouts
- **Global Hotkeys**: Keyboard shortcuts for window management
- **Widget System**: HTML-based desktop widgets
- **Multi-Interface**: Both native and web-based configuration
- **Performance**: Rust backend for minimal resource usage
- **Extensibility**: Lua scripting for custom behaviors
