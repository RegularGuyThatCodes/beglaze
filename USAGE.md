# Beglaze Usage Guide

## Installation

### Windows
```powershell
.\build.ps1 --install
```

### WSL/Linux
```bash
chmod +x build.sh
./build.sh --install
```

## Quick Start

1. **Launch Backend**:
   ```
   cargo run
   ```

2. **Open Web Interface**:
   Navigate to `http://localhost:8080`

3. **Launch C# UI** (optional):
   ```
   cd ui/BeglazeUI
   dotnet run
   ```

## Default Hotkeys

| Action | Hotkey | Description |
|--------|--------|-------------|
| Move Left | `Win+Shift+Left` | Move active window left in grid |
| Move Right | `Win+Shift+Right` | Move active window right in grid |
| Move Up | `Win+Shift+Up` | Move active window up in grid |
| Move Down | `Win+Shift+Down` | Move active window down in grid |
| Snap Window | `Win+Ctrl+Enter` | Snap active window to nearest grid cell |
| Toggle Grid | `Win+Alt+G` | Show/hide grid overlay |
| Refresh Grid | `Win+Alt+R` | Refresh grid layout |
| Preset 1 | `Win+Ctrl+1` | Move to top-left quadrant |
| Preset 2 | `Win+Ctrl+2` | Move to top-right quadrant |
| Preset 3 | `Win+Ctrl+3` | Move to bottom-left strip |

## Grid Layouts

### Default (3x4)
- 3 rows, 4 columns
- 10px margin, 5px padding
- Best for standard monitors

### Ultrawide (2x6)
- 2 rows, 6 columns
- 15px margin, 8px padding
- Optimized for ultrawide displays

### Vertical (4x2)
- 4 rows, 2 columns
- 12px margin, 6px padding
- For vertical monitor setups

## Widget Management

### Built-in Widgets

**Digital Clock**
- Location: Top-right corner
- Updates every second
- Transparent background

**System Monitor**
- Real-time CPU, RAM, disk usage
- Network activity display
- Process count

### Creating Custom Widgets

1. Create HTML file in `widgets/[name]/`
2. Add CSS for styling
3. Include JavaScript for functionality
4. Configure via web interface

## Configuration

### Lua Configuration
Edit `config/default.lua` to customize:
- Grid layouts
- Hotkey mappings
- Widget behavior
- Window exclusions

### Web Interface
- Grid configuration with live preview
- Widget management
- Hotkey customization
- Appearance settings

### C# Interface
- Native Windows integration
- Advanced grid editing
- Widget creation wizard
- System settings

## Troubleshooting

### Backend Not Starting
- Check if port 8080 is available
- Verify Rust installation
- Run with `RUST_LOG=debug cargo run`

### Hotkeys Not Working
- Run as administrator
- Check for conflicting applications
- Verify hotkey registration in logs

### Widgets Not Displaying
- Check widget HTML/CSS/JS files
- Verify widget configuration
- Check browser console for errors

### C# UI Issues
- Ensure .NET 8.0 is installed
- Check for missing dependencies
- Run `dotnet restore` in UI directory

## Advanced Usage

### Custom Grid Layouts
```lua
beglaze.add_layout({
    name = "custom",
    rows = 3,
    cols = 5,
    margin = 20,
    padding = 10
})
```

### Window Exclusions
```lua
beglaze.exclusions.window_classes = {
    "Shell_TrayWnd",
    "CustomAppClass"
}
```

### Automation Rules
```lua
function beglaze.on_window_created(window_info)
    if window_info.class_name == "Notepad" then
        return {row = 0, col = 0, width = 2, height = 2}
    end
end
```

## Performance Tips

- Use release builds for production
- Limit number of active widgets
- Adjust update intervals for widgets
- Enable hardware acceleration in browser
