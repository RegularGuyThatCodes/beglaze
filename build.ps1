param(
    [switch]$Release,
    [switch]$Clean,
    [switch]$Install
)

$ErrorActionPreference = "Stop"

Write-Host "Building Beglaze..." -ForegroundColor Green

if ($Clean) {
    Write-Host "Cleaning previous builds..." -ForegroundColor Yellow
    if (Test-Path "target") { Remove-Item -Recurse -Force "target" }
    if (Test-Path "ui\BeglazeUI\bin") { Remove-Item -Recurse -Force "ui\BeglazeUI\bin" }
    if (Test-Path "ui\BeglazeUI\obj") { Remove-Item -Recurse -Force "ui\BeglazeUI\obj" }
    if (Test-Path "native\win32_bridge.dll") { Remove-Item -Force "native\win32_bridge.dll" }
}

Write-Host "Building C native library..." -ForegroundColor Cyan
Push-Location "native"
try {
    if (Get-Command gcc -ErrorAction SilentlyContinue) {
        gcc -Wall -Wextra -O2 -shared -fPIC -o win32_bridge.dll win32_bridge.c -luser32 -lgdi32 -ldwmapi -lshell32
    } else {
        Write-Host "GCC not found, trying cl.exe..." -ForegroundColor Yellow
        cl /LD win32_bridge.c user32.lib gdi32.lib dwmapi.lib shell32.lib
    }
    Write-Host "Native library built successfully" -ForegroundColor Green
} catch {
    Write-Error "Failed to build native library: $_"
} finally {
    Pop-Location
}

Write-Host "Building Rust backend..." -ForegroundColor Cyan
$buildType = if ($Release) { "--release" } else { "" }
cargo build $buildType
if ($LASTEXITCODE -ne 0) {
    Write-Error "Rust build failed"
}
Write-Host "Rust backend built successfully" -ForegroundColor Green

Write-Host "Building C# frontend..." -ForegroundColor Cyan
Push-Location "ui\BeglazeUI"
try {
    $buildConfig = if ($Release) { "Release" } else { "Debug" }
    dotnet build -c $buildConfig
    if ($LASTEXITCODE -ne 0) {
        Write-Error "C# build failed"
    }
    Write-Host "C# frontend built successfully" -ForegroundColor Green
} finally {
    Pop-Location
}

Write-Host "Installing Python dependencies..." -ForegroundColor Cyan
Push-Location "python"
try {
    if (Get-Command python -ErrorAction SilentlyContinue) {
        python -m pip install -r requirements.txt --quiet
        Write-Host "Python dependencies installed" -ForegroundColor Green
    } else {
        Write-Host "Python not found, skipping Python dependencies" -ForegroundColor Yellow
    }
} catch {
    Write-Warning "Some Python dependencies may have failed to install"
} finally {
    Pop-Location
}

if ($Install) {
    Write-Host "Installing Beglaze..." -ForegroundColor Cyan
    
    $installDir = "$env:LOCALAPPDATA\Beglaze"
    if (!(Test-Path $installDir)) {
        New-Item -ItemType Directory -Path $installDir -Force | Out-Null
    }
    
    $targetDir = if ($Release) { "target\release" } else { "target\debug" }
    Copy-Item "$targetDir\beglaze.exe" "$installDir\" -Force
    Copy-Item "native\win32_bridge.dll" "$installDir\" -Force
    Copy-Item "config" "$installDir\" -Recurse -Force
    Copy-Item "widgets" "$installDir\" -Recurse -Force
    Copy-Item "static" "$installDir\" -Recurse -Force
    
    $uiTargetDir = if ($Release) { "ui\BeglazeUI\bin\Release\net8.0-windows" } else { "ui\BeglazeUI\bin\Debug\net8.0-windows" }
    Copy-Item "$uiTargetDir\*" "$installDir\ui\" -Recurse -Force
    
    Write-Host "Beglaze installed to $installDir" -ForegroundColor Green
    
    $shortcutPath = "$env:USERPROFILE\Desktop\Beglaze.lnk"
    $shell = New-Object -ComObject WScript.Shell
    $shortcut = $shell.CreateShortcut($shortcutPath)
    $shortcut.TargetPath = "$installDir\beglaze.exe"
    $shortcut.WorkingDirectory = $installDir
    $shortcut.Description = "Beglaze Window Tiling System"
    $shortcut.Save()
    
    Write-Host "Desktop shortcut created" -ForegroundColor Green
}

Write-Host "Build completed successfully!" -ForegroundColor Green
Write-Host ""
Write-Host "To run Beglaze:" -ForegroundColor White
Write-Host "  Backend: cargo run" -ForegroundColor Gray
Write-Host "  Frontend: cd ui\BeglazeUI && dotnet run" -ForegroundColor Gray
Write-Host "  Web UI: Open http://localhost:8080 in browser" -ForegroundColor Gray
