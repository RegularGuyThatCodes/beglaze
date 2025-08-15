use std::sync::Arc;
use tokio::sync::RwLock;
use winapi::um::winuser::*;
use winapi::shared::minwindef::*;
use winapi::shared::windef::*;
use crate::{WindowManager, GridSystem};
use crate::grid::GridPosition;

pub struct HotkeyManager {
    window_manager: Arc<RwLock<WindowManager>>,
    grid_system: Arc<RwLock<GridSystem>>,
}

impl HotkeyManager {
    pub fn new(
        window_manager: Arc<RwLock<WindowManager>>,
        grid_system: Arc<RwLock<GridSystem>>,
    ) -> Self {
        Self {
            window_manager,
            grid_system,
        }
    }

    pub async fn handle_hotkey(&self, key_code: u32, modifiers: u32) {
        match (modifiers, key_code) {
            (MOD_WIN | MOD_SHIFT, VK_LEFT) => {
                self.move_active_window_left().await;
            }
            (MOD_WIN | MOD_SHIFT, VK_RIGHT) => {
                self.move_active_window_right().await;
            }
            (MOD_WIN | MOD_SHIFT, VK_UP) => {
                self.move_active_window_up().await;
            }
            (MOD_WIN | MOD_SHIFT, VK_DOWN) => {
                self.move_active_window_down().await;
            }
            (MOD_WIN | MOD_CONTROL, VK_RETURN) => {
                self.snap_active_window().await;
            }
            (MOD_WIN | MOD_CONTROL, ord @ b'1'..=b'9') => {
                self.move_to_preset_position((ord - b'1') as u32).await;
            }
            (MOD_WIN | MOD_ALT, VK_G) => {
                self.toggle_grid_overlay().await;
            }
            (MOD_WIN | MOD_ALT, VK_R) => {
                self.refresh_grid().await;
            }
            _ => {}
        }
    }

    async fn move_active_window_left(&self) {
        if let Some(hwnd) = get_foreground_window() {
            let wm = self.window_manager.read().await;
            if let Some(window) = wm.get_window(hwnd) {
                if let Some(mut pos) = window.grid_position {
                    if pos.col > 0 {
                        pos.col -= 1;
                        drop(wm);
                        let mut wm = self.window_manager.write().await;
                        wm.move_window_to_grid(hwnd, pos).await;
                    }
                }
            }
        }
    }

    async fn move_active_window_right(&self) {
        if let Some(hwnd) = get_foreground_window() {
            let wm = self.window_manager.read().await;
            let grid = self.grid_system.read().await;
            if let Some(window) = wm.get_window(hwnd) {
                if let Some(mut pos) = window.grid_position {
                    if pos.col + pos.width < grid.current_layout.cols {
                        pos.col += 1;
                        drop(wm);
                        drop(grid);
                        let mut wm = self.window_manager.write().await;
                        wm.move_window_to_grid(hwnd, pos).await;
                    }
                }
            }
        }
    }

    async fn move_active_window_up(&self) {
        if let Some(hwnd) = get_foreground_window() {
            let wm = self.window_manager.read().await;
            if let Some(window) = wm.get_window(hwnd) {
                if let Some(mut pos) = window.grid_position {
                    if pos.row > 0 {
                        pos.row -= 1;
                        drop(wm);
                        let mut wm = self.window_manager.write().await;
                        wm.move_window_to_grid(hwnd, pos).await;
                    }
                }
            }
        }
    }

    async fn move_active_window_down(&self) {
        if let Some(hwnd) = get_foreground_window() {
            let wm = self.window_manager.read().await;
            let grid = self.grid_system.read().await;
            if let Some(window) = wm.get_window(hwnd) {
                if let Some(mut pos) = window.grid_position {
                    if pos.row + pos.height < grid.current_layout.rows {
                        pos.row += 1;
                        drop(wm);
                        drop(grid);
                        let mut wm = self.window_manager.write().await;
                        wm.move_window_to_grid(hwnd, pos).await;
                    }
                }
            }
        }
    }

    async fn snap_active_window(&self) {
        if let Some(hwnd) = get_foreground_window() {
            let mut wm = self.window_manager.write().await;
            wm.snap_window_to_grid(hwnd).await;
        }
    }

    async fn move_to_preset_position(&self, preset: u32) {
        if let Some(hwnd) = get_foreground_window() {
            let position = match preset {
                0 => GridPosition { row: 0, col: 0, width: 2, height: 2 },
                1 => GridPosition { row: 0, col: 2, width: 2, height: 2 },
                2 => GridPosition { row: 2, col: 0, width: 2, height: 1 },
                3 => GridPosition { row: 2, col: 2, width: 2, height: 1 },
                4 => GridPosition { row: 0, col: 0, width: 1, height: 3 },
                5 => GridPosition { row: 0, col: 1, width: 2, height: 3 },
                6 => GridPosition { row: 0, col: 3, width: 1, height: 3 },
                7 => GridPosition { row: 0, col: 0, width: 4, height: 1 },
                8 => GridPosition { row: 1, col: 0, width: 4, height: 2 },
                _ => return,
            };

            let mut wm = self.window_manager.write().await;
            wm.move_window_to_grid(hwnd, position).await;
        }
    }

    async fn toggle_grid_overlay(&self) {
        
    }

    async fn refresh_grid(&self) {
        let mut grid = self.grid_system.write().await;
        grid.update_screen_rect();
        grid.generate_cells();
    }
}

fn get_foreground_window() -> Option<HWND> {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_null() {
            None
        } else {
            Some(hwnd)
        }
    }
}

pub async fn start_hotkey_handler(
    window_manager: Arc<RwLock<WindowManager>>,
    grid_system: Arc<RwLock<GridSystem>>,
) {
    let hotkey_manager = HotkeyManager::new(window_manager, grid_system);
    
    unsafe {
        RegisterHotKey(std::ptr::null_mut(), 1, MOD_WIN | MOD_SHIFT, VK_LEFT);
        RegisterHotKey(std::ptr::null_mut(), 2, MOD_WIN | MOD_SHIFT, VK_RIGHT);
        RegisterHotKey(std::ptr::null_mut(), 3, MOD_WIN | MOD_SHIFT, VK_UP);
        RegisterHotKey(std::ptr::null_mut(), 4, MOD_WIN | MOD_SHIFT, VK_DOWN);
        RegisterHotKey(std::ptr::null_mut(), 5, MOD_WIN | MOD_CONTROL, VK_RETURN);
        RegisterHotKey(std::ptr::null_mut(), 6, MOD_WIN | MOD_ALT, b'G' as u32);
        RegisterHotKey(std::ptr::null_mut(), 7, MOD_WIN | MOD_ALT, b'R' as u32);
        
        for i in 0..9 {
            RegisterHotKey(std::ptr::null_mut(), 10 + i, MOD_WIN | MOD_CONTROL, (b'1' + i as u8) as u32);
        }
    }

    loop {
        unsafe {
            let mut msg: MSG = std::mem::zeroed();
            if GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                if msg.message == WM_HOTKEY {
                    let hotkey_id = msg.wParam as u32;
                    match hotkey_id {
                        1 => hotkey_manager.handle_hotkey(VK_LEFT, MOD_WIN | MOD_SHIFT).await,
                        2 => hotkey_manager.handle_hotkey(VK_RIGHT, MOD_WIN | MOD_SHIFT).await,
                        3 => hotkey_manager.handle_hotkey(VK_UP, MOD_WIN | MOD_SHIFT).await,
                        4 => hotkey_manager.handle_hotkey(VK_DOWN, MOD_WIN | MOD_SHIFT).await,
                        5 => hotkey_manager.handle_hotkey(VK_RETURN, MOD_WIN | MOD_CONTROL).await,
                        6 => hotkey_manager.handle_hotkey(b'G' as u32, MOD_WIN | MOD_ALT).await,
                        7 => hotkey_manager.handle_hotkey(b'R' as u32, MOD_WIN | MOD_ALT).await,
                        10..=18 => {
                            let key = (b'1' + (hotkey_id - 10) as u8) as u32;
                            hotkey_manager.handle_hotkey(key, MOD_WIN | MOD_CONTROL).await;
                        }
                        _ => {}
                    }
                }
            }
        }
    }
}
