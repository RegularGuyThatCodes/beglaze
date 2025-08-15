use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use winapi::um::winuser::*;
use winapi::um::dwmapi::*;
use winapi::shared::windef::*;
use winapi::shared::minwindef::*;
use crate::grid::GridPosition;
use crate::native;

#[derive(Debug, Clone)]
pub struct WindowInfo {
    pub hwnd: HWND,
    pub title: String,
    pub rect: RECT,
    pub process_id: u32,
    pub class_name: String,
    pub is_visible: bool,
    pub is_minimized: bool,
    pub is_maximized: bool,
    pub grid_position: Option<GridPosition>,
}

pub struct WindowManager {
    windows: HashMap<isize, WindowInfo>,
    excluded_classes: Vec<String>,
    grid_system: Option<Arc<RwLock<crate::grid::GridSystem>>>,
}

impl WindowManager {
    pub fn new() -> Self {
        Self {
            windows: HashMap::new(),
            excluded_classes: vec![
                "Shell_TrayWnd".to_string(),
                "DV2ControlHost".to_string(),
                "MsgrIMEWindowClass".to_string(),
                "SysShadow".to_string(),
                "Button".to_string(),
            ],
            grid_system: None,
        }
    }

    pub fn set_grid_system(&mut self, grid_system: Arc<RwLock<crate::grid::GridSystem>>) {
        self.grid_system = Some(grid_system);
    }

    pub async fn refresh_windows(&mut self) {
        self.windows.clear();
        unsafe {
            EnumWindows(Some(enum_windows_proc), self as *mut _ as LPARAM);
        }
    }

    pub fn get_window(&self, hwnd: HWND) -> Option<&WindowInfo> {
        self.windows.get(&(hwnd as isize))
    }

    pub fn get_all_windows(&self) -> &HashMap<isize, WindowInfo> {
        &self.windows
    }

    pub async fn move_window_to_grid(&mut self, hwnd: HWND, position: GridPosition) -> bool {
        if let Some(grid_system) = &self.grid_system {
            let grid = grid_system.read().await;
            if let Some(rect) = grid.get_cell_rect(position) {
                return native::move_window(hwnd, rect.left, rect.top, 
                    rect.right - rect.left, rect.bottom - rect.top);
            }
        }
        false
    }

    pub async fn snap_window_to_grid(&mut self, hwnd: HWND) -> bool {
        if let Some(window) = self.windows.get(&(hwnd as isize)) {
            if let Some(grid_system) = &self.grid_system {
                let grid = grid_system.read().await;
                if let Some(position) = grid.find_best_position(&window.rect) {
                    return self.move_window_to_grid(hwnd, position).await;
                }
            }
        }
        false
    }

    pub fn add_window(&mut self, hwnd: HWND) {
        if let Some(window_info) = self.create_window_info(hwnd) {
            self.windows.insert(hwnd as isize, window_info);
        }
    }

    fn create_window_info(&self, hwnd: HWND) -> Option<WindowInfo> {
        let title = native::get_window_title(hwnd);
        let class_name = native::get_window_class_name(hwnd);
        
        if self.excluded_classes.contains(&class_name) {
            return None;
        }

        let rect = native::get_window_rect(hwnd);
        let process_id = native::get_window_process_id(hwnd);
        let is_visible = native::is_window_visible(hwnd);
        let is_minimized = native::is_window_minimized(hwnd);
        let is_maximized = native::is_window_maximized(hwnd);

        Some(WindowInfo {
            hwnd,
            title,
            rect,
            process_id,
            class_name,
            is_visible,
            is_minimized,
            is_maximized,
            grid_position: None,
        })
    }
}

unsafe extern "system" fn enum_windows_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let window_manager = &mut *(lparam as *mut WindowManager);
    window_manager.add_window(hwnd);
    TRUE
}

pub async fn start_window_monitor(
    window_manager: Arc<RwLock<WindowManager>>,
    grid_system: Arc<RwLock<crate::grid::GridSystem>>,
) {
    {
        let mut wm = window_manager.write().await;
        wm.set_grid_system(grid_system);
    }

    loop {
        {
            let mut wm = window_manager.write().await;
            wm.refresh_windows().await;
        }
        tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;
    }
}
