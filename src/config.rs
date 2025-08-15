use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use mlua::Lua;
use crate::grid::GridLayout;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BeglazeConfig {
    pub grid_layouts: HashMap<String, GridLayout>,
    pub hotkeys: HotkeyConfig,
    pub widgets: WidgetConfig,
    pub appearance: AppearanceConfig,
    pub behavior: BehaviorConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HotkeyConfig {
    pub move_left: String,
    pub move_right: String,
    pub move_up: String,
    pub move_down: String,
    pub snap_window: String,
    pub toggle_grid: String,
    pub refresh_grid: String,
    pub preset_positions: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WidgetConfig {
    pub enabled: bool,
    pub auto_load: bool,
    pub widget_directory: String,
    pub default_transparency: f32,
    pub default_always_on_top: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppearanceConfig {
    pub grid_color: String,
    pub grid_opacity: f32,
    pub highlight_color: String,
    pub show_grid_numbers: bool,
    pub animation_duration: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BehaviorConfig {
    pub auto_snap: bool,
    pub snap_threshold: i32,
    pub window_padding: i32,
    pub ignore_minimized: bool,
    pub multi_monitor_support: bool,
}

pub struct ConfigManager {
    config: BeglazeConfig,
    config_path: PathBuf,
    lua: Lua,
}

impl ConfigManager {
    pub fn new() -> Self {
        let config_path = PathBuf::from("config/beglaze.json");
        let config = Self::load_default_config();
        
        let mut manager = Self {
            config,
            config_path,
            lua: Lua::new(),
        };
        
        manager.setup_lua_environment();
        manager.load_config();
        manager
    }

    fn load_default_config() -> BeglazeConfig {
        let mut grid_layouts = HashMap::new();
        grid_layouts.insert("default".to_string(), GridLayout {
            name: "default".to_string(),
            rows: 3,
            cols: 4,
            margin: 10,
            padding: 5,
        });
        
        grid_layouts.insert("ultrawide".to_string(), GridLayout {
            name: "ultrawide".to_string(),
            rows: 2,
            cols: 6,
            margin: 15,
            padding: 8,
        });

        let mut preset_positions = HashMap::new();
        preset_positions.insert("1".to_string(), "Win+Ctrl+1".to_string());
        preset_positions.insert("2".to_string(), "Win+Ctrl+2".to_string());
        preset_positions.insert("3".to_string(), "Win+Ctrl+3".to_string());

        BeglazeConfig {
            grid_layouts,
            hotkeys: HotkeyConfig {
                move_left: "Win+Shift+Left".to_string(),
                move_right: "Win+Shift+Right".to_string(),
                move_up: "Win+Shift+Up".to_string(),
                move_down: "Win+Shift+Down".to_string(),
                snap_window: "Win+Ctrl+Enter".to_string(),
                toggle_grid: "Win+Alt+G".to_string(),
                refresh_grid: "Win+Alt+R".to_string(),
                preset_positions,
            },
            widgets: WidgetConfig {
                enabled: true,
                auto_load: true,
                widget_directory: "widgets".to_string(),
                default_transparency: 0.9,
                default_always_on_top: true,
            },
            appearance: AppearanceConfig {
                grid_color: "#00FF00".to_string(),
                grid_opacity: 0.3,
                highlight_color: "#FF0000".to_string(),
                show_grid_numbers: true,
                animation_duration: 200,
            },
            behavior: BehaviorConfig {
                auto_snap: true,
                snap_threshold: 50,
                window_padding: 5,
                ignore_minimized: true,
                multi_monitor_support: true,
            },
        }
    }

    fn setup_lua_environment(&mut self) {
        let globals = self.lua.globals();
        
        let config_api = self.lua.create_table().unwrap();
        
        let set_grid_layout = self.lua.create_function(|_, (name, rows, cols, margin, padding): (String, u32, u32, i32, i32)| {
            Ok(format!("Grid layout {} set: {}x{} margin:{} padding:{}", name, rows, cols, margin, padding))
        }).unwrap();
        
        config_api.set("set_grid_layout", set_grid_layout).unwrap();
        globals.set("config", config_api).unwrap();
    }

    pub fn load_config(&mut self) {
        if let Ok(content) = fs::read_to_string(&self.config_path) {
            if let Ok(config) = serde_json::from_str::<BeglazeConfig>(&content) {
                self.config = config;
            }
        }
    }

    pub fn save_config(&self) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(parent) = self.config_path.parent() {
            fs::create_dir_all(parent)?;
        }
        
        let content = serde_json::to_string_pretty(&self.config)?;
        fs::write(&self.config_path, content)?;
        Ok(())
    }

    pub fn get_config(&self) -> &BeglazeConfig {
        &self.config
    }

    pub fn update_grid_layout(&mut self, name: String, layout: GridLayout) {
        self.config.grid_layouts.insert(name, layout);
    }

    pub fn get_grid_layout(&self, name: &str) -> Option<&GridLayout> {
        self.config.grid_layouts.get(name)
    }

    pub fn set_hotkey(&mut self, action: &str, hotkey: String) {
        match action {
            "move_left" => self.config.hotkeys.move_left = hotkey,
            "move_right" => self.config.hotkeys.move_right = hotkey,
            "move_up" => self.config.hotkeys.move_up = hotkey,
            "move_down" => self.config.hotkeys.move_down = hotkey,
            "snap_window" => self.config.hotkeys.snap_window = hotkey,
            "toggle_grid" => self.config.hotkeys.toggle_grid = hotkey,
            "refresh_grid" => self.config.hotkeys.refresh_grid = hotkey,
            _ => {}
        }
    }

    pub fn execute_lua_config(&self, lua_code: &str) -> Result<String, String> {
        match self.lua.load(lua_code).exec() {
            Ok(_) => Ok("Configuration executed successfully".to_string()),
            Err(e) => Err(format!("Lua error: {}", e)),
        }
    }

    pub fn set_appearance(&mut self, appearance: AppearanceConfig) {
        self.config.appearance = appearance;
    }

    pub fn set_behavior(&mut self, behavior: BehaviorConfig) {
        self.config.behavior = behavior;
    }

    pub fn export_config(&self) -> Result<String, Box<dyn std::error::Error>> {
        Ok(serde_json::to_string_pretty(&self.config)?)
    }

    pub fn import_config(&mut self, config_json: &str) -> Result<(), Box<dyn std::error::Error>> {
        let config: BeglazeConfig = serde_json::from_str(config_json)?;
        self.config = config;
        Ok(())
    }
}
