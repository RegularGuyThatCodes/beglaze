#!/bin/bash

set -e

RELEASE=false
CLEAN=false
INSTALL=false

while [[ $# -gt 0 ]]; do
    case $1 in
        --release)
            RELEASE=true
            shift
            ;;
        --clean)
            CLEAN=true
            shift
            ;;
        --install)
            INSTALL=true
            shift
            ;;
        *)
            echo "Unknown option $1"
            exit 1
            ;;
    esac
done

echo -e "\033[32mBuilding Beglaze...\033[0m"

if [ "$CLEAN" = true ]; then
    echo -e "\033[33mCleaning previous builds...\033[0m"
    rm -rf target/
    rm -rf ui/BeglazeUI/bin/
    rm -rf ui/BeglazeUI/obj/
    rm -f native/win32_bridge.dll
    rm -f native/win32_bridge.so
fi

echo -e "\033[36mBuilding C native library...\033[0m"
cd native
if command -v gcc &> /dev/null; then
    if [[ "$OSTYPE" == "linux-gnu"* ]]; then
        gcc -Wall -Wextra -O2 -shared -fPIC -o win32_bridge.so win32_bridge.c -lX11 -lXrandr
    else
        gcc -Wall -Wextra -O2 -shared -fPIC -o win32_bridge.dll win32_bridge.c -luser32 -lgdi32 -ldwmapi -lshell32
    fi
    echo -e "\033[32mNative library built successfully\033[0m"
else
    echo -e "\033[31mGCC not found, skipping native library build\033[0m"
fi
cd ..

echo -e "\033[36mBuilding Rust backend...\033[0m"
if [ "$RELEASE" = true ]; then
    cargo build --release
else
    cargo build
fi
echo -e "\033[32mRust backend built successfully\033[0m"

echo -e "\033[36mBuilding C# frontend...\033[0m"
cd ui/BeglazeUI
if command -v dotnet &> /dev/null; then
    if [ "$RELEASE" = true ]; then
        dotnet build -c Release
    else
        dotnet build -c Debug
    fi
    echo -e "\033[32mC# frontend built successfully\033[0m"
else
    echo -e "\033[33mdotnet not found, skipping C# frontend build\033[0m"
fi
cd ../..

echo -e "\033[36mInstalling Python dependencies...\033[0m"
cd python
if command -v python3 &> /dev/null; then
    python3 -m pip install -r requirements.txt --quiet --user
    echo -e "\033[32mPython dependencies installed\033[0m"
elif command -v python &> /dev/null; then
    python -m pip install -r requirements.txt --quiet --user
    echo -e "\033[32mPython dependencies installed\033[0m"
else
    echo -e "\033[33mPython not found, skipping Python dependencies\033[0m"
fi
cd ..

if [ "$INSTALL" = true ]; then
    echo -e "\033[36mInstalling Beglaze...\033[0m"
    
    INSTALL_DIR="$HOME/.local/share/beglaze"
    mkdir -p "$INSTALL_DIR"
    
    if [ "$RELEASE" = true ]; then
        TARGET_DIR="target/release"
        UI_TARGET_DIR="ui/BeglazeUI/bin/Release/net8.0-windows"
    else
        TARGET_DIR="target/debug"
        UI_TARGET_DIR="ui/BeglazeUI/bin/Debug/net8.0-windows"
    fi
    
    cp "$TARGET_DIR/beglaze" "$INSTALL_DIR/" 2>/dev/null || echo "Rust binary not found"
    cp native/win32_bridge.* "$INSTALL_DIR/" 2>/dev/null || echo "Native library not found"
    cp -r config "$INSTALL_DIR/"
    cp -r widgets "$INSTALL_DIR/"
    cp -r static "$INSTALL_DIR/"
    
    if [ -d "$UI_TARGET_DIR" ]; then
        mkdir -p "$INSTALL_DIR/ui"
        cp -r "$UI_TARGET_DIR"/* "$INSTALL_DIR/ui/"
    fi
    
    echo -e "\033[32mBeglaze installed to $INSTALL_DIR\033[0m"
    
    DESKTOP_FILE="$HOME/.local/share/applications/beglaze.desktop"
    cat > "$DESKTOP_FILE" << EOF
[Desktop Entry]
Name=Beglaze
Comment=Advanced Window Tiling and Widget System
Exec=$INSTALL_DIR/beglaze
Icon=applications-system
Terminal=false
Type=Application
Categories=Utility;System;
EOF
    
    echo -e "\033[32mDesktop entry created\033[0m"
fi

echo -e "\033[32mBuild completed successfully!\033[0m"
echo ""
echo -e "\033[37mTo run Beglaze:\033[0m"
echo -e "\033[90m  Backend: cargo run\033[0m"
echo -e "\033[90m  Frontend: cd ui/BeglazeUI && dotnet run\033[0m"
echo -e "\033[90m  Web UI: Open http://localhost:8080 in browser\033[0m"
