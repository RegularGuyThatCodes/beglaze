# Beglaze

Advanced widget creator and window tiling system for Windows with grid-based snapping and customizable components.

## Features

- **Grid-based Window Tiling**: Clean window sorting with no overlapping
- **Customizable Widget System**: HTML/CSS/JS widgets with OpenGL + Electron compatibility
- **Global Hotkeys**: Keyboard shortcuts for window movement and grid editing
- **Multi-Interface**: Both native C# UI and web-based control panel
- **Lua Configuration**: Flexible scripting for layouts and behaviors
- **Real-time Monitoring**: System widgets with live performance data

## Architecture

- **Rust**: High-performance window management and grid system
- **C**: Win32 API integration for low-level operations
- **C#/WPF**: Native Windows frontend with modern dark theme
- **Python**: System monitoring and utility services
- **Lua**: Configuration engine for layouts and rules
- **HTML/CSS/JS**: Widget framework with modern styling

## Quick Start

### Build
```powershell
# Windows
.\build.ps1 --install

# WSL/Linux
chmod +x build.sh
./build.sh --install
```

### Run
```bash
# Start backend
cargo run

# Open web interface
# Navigate to http://localhost:8080

# Launch C# UI (optional)
cd ui/BeglazeUI && dotnet run
```

## Default Hotkeys

- `Win+Shift+Arrow Keys` - Move window in grid
- `Win+Ctrl+Enter` - Snap window to grid
- `Win+Alt+G` - Toggle grid overlay
- `Win+Ctrl+1-9` - Move to preset positions

## Project Structure

```
beglaze/
├── src/           # Rust backend (window management, grid system)
├── native/        # C Win32 API bridge
├── ui/            # C# WPF frontend
├── python/        # System services and utilities
├── config/        # Lua configuration files
├── widgets/       # HTML/CSS/JS widget components
├── static/        # Web interface files
├── build.ps1      # Windows build script
└── build.sh       # Linux/WSL build script
```

## Documentation

- [Architecture Guide](ARCHITECTURE.md) - System design and components
- [Usage Guide](USAGE.md) - Detailed usage instructions and configuration

## Built-in Widgets

- **Digital Clock**: Modern transparent clock with date/time
- **System Monitor**: Real-time CPU, RAM, disk, and network metrics

Create custom widgets using HTML/CSS/JS with full OpenGL and Electron compatibility.
