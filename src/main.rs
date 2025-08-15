use beglaze_core::*;
use std::sync::Arc;
use tokio::sync::RwLock;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    env_logger::init();
    
    let window_manager = Arc::new(RwLock::new(WindowManager::new()));
    let grid_system = Arc::new(RwLock::new(GridSystem::new()));
    let widget_manager = Arc::new(RwLock::new(WidgetManager::new()));
    let config_manager = Arc::new(RwLock::new(ConfigManager::new()));
    
    let server = server::start_server(
        window_manager.clone(),
        grid_system.clone(),
        widget_manager.clone(),
        config_manager.clone(),
    );
    
    let hotkey_handler = hotkeys::start_hotkey_handler(
        window_manager.clone(),
        grid_system.clone(),
    );
    
    let window_monitor = windows::start_window_monitor(
        window_manager.clone(),
        grid_system.clone(),
    );
    
    tokio::select! {
        _ = server => {},
        _ = hotkey_handler => {},
        _ = window_monitor => {},
    }
    
    Ok(())
}
