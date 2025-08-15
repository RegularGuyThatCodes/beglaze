use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use uuid::Uuid;
use mlua::{Lua, Table, Function};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Widget {
    pub id: String,
    pub name: String,
    pub widget_type: WidgetType,
    pub position: WidgetPosition,
    pub size: WidgetSize,
    pub config: WidgetConfig,
    pub enabled: bool,
    pub z_index: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum WidgetType {
    Html,
    Native,
    OpenGL,
    Electron,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WidgetPosition {
    pub x: i32,
    pub y: i32,
    pub anchor: AnchorPoint,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AnchorPoint {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
    Center,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WidgetSize {
    pub width: u32,
    pub height: u32,
    pub resizable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WidgetConfig {
    pub html_file: Option<String>,
    pub css_file: Option<String>,
    pub js_file: Option<String>,
    pub lua_config: Option<String>,
    pub update_interval: Option<u64>,
    pub transparent: bool,
    pub always_on_top: bool,
    pub click_through: bool,
}

pub struct WidgetManager {
    widgets: HashMap<String, Widget>,
    lua: Lua,
    widget_directory: PathBuf,
}

impl WidgetManager {
    pub fn new() -> Self {
        let mut manager = Self {
            widgets: HashMap::new(),
            lua: Lua::new(),
            widget_directory: PathBuf::from("widgets"),
        };
        
        manager.setup_lua_environment();
        manager.load_default_widgets();
        manager
    }

    fn setup_lua_environment(&mut self) {
        let globals = self.lua.globals();
        
        let widget_api = self.lua.create_table().unwrap();
        
        let create_widget = self.lua.create_function(|_, (name, widget_type, config): (String, String, Table)| {
            Ok(format!("Widget {} created with type {}", name, widget_type))
        }).unwrap();
        
        widget_api.set("create", create_widget).unwrap();
        globals.set("widget", widget_api).unwrap();
        
        let system_api = self.lua.create_table().unwrap();
        
        let get_screen_size = self.lua.create_function(|_, ()| {
            let rect = crate::native::get_screen_rect();
            Ok((rect.right - rect.left, rect.bottom - rect.top))
        }).unwrap();
        
        system_api.set("get_screen_size", get_screen_size).unwrap();
        globals.set("system", system_api).unwrap();
    }

    fn load_default_widgets(&mut self) {
        let clock_widget = Widget {
            id: Uuid::new_v4().to_string(),
            name: "Digital Clock".to_string(),
            widget_type: WidgetType::Html,
            position: WidgetPosition {
                x: 50,
                y: 50,
                anchor: AnchorPoint::TopRight,
            },
            size: WidgetSize {
                width: 200,
                height: 80,
                resizable: false,
            },
            config: WidgetConfig {
                html_file: Some("widgets/clock/clock.html".to_string()),
                css_file: Some("widgets/clock/clock.css".to_string()),
                js_file: Some("widgets/clock/clock.js".to_string()),
                lua_config: Some("widgets/clock/config.lua".to_string()),
                update_interval: Some(1000),
                transparent: true,
                always_on_top: true,
                click_through: false,
            },
            enabled: true,
            z_index: 100,
        };

        let system_monitor = Widget {
            id: Uuid::new_v4().to_string(),
            name: "System Monitor".to_string(),
            widget_type: WidgetType::Html,
            position: WidgetPosition {
                x: 50,
                y: 150,
                anchor: AnchorPoint::TopRight,
            },
            size: WidgetSize {
                width: 250,
                height: 150,
                resizable: true,
            },
            config: WidgetConfig {
                html_file: Some("widgets/system/system.html".to_string()),
                css_file: Some("widgets/system/system.css".to_string()),
                js_file: Some("widgets/system/system.js".to_string()),
                lua_config: Some("widgets/system/config.lua".to_string()),
                update_interval: Some(2000),
                transparent: true,
                always_on_top: true,
                click_through: false,
            },
            enabled: true,
            z_index: 99,
        };

        self.widgets.insert(clock_widget.id.clone(), clock_widget);
        self.widgets.insert(system_monitor.id.clone(), system_monitor);
    }

    pub fn create_widget(&mut self, widget: Widget) -> String {
        let id = widget.id.clone();
        self.widgets.insert(id.clone(), widget);
        id
    }

    pub fn get_widget(&self, id: &str) -> Option<&Widget> {
        self.widgets.get(id)
    }

    pub fn get_all_widgets(&self) -> &HashMap<String, Widget> {
        &self.widgets
    }

    pub fn update_widget(&mut self, id: &str, widget: Widget) -> bool {
        if self.widgets.contains_key(id) {
            self.widgets.insert(id.to_string(), widget);
            true
        } else {
            false
        }
    }

    pub fn delete_widget(&mut self, id: &str) -> bool {
        self.widgets.remove(id).is_some()
    }

    pub fn enable_widget(&mut self, id: &str) -> bool {
        if let Some(widget) = self.widgets.get_mut(id) {
            widget.enabled = true;
            true
        } else {
            false
        }
    }

    pub fn disable_widget(&mut self, id: &str) -> bool {
        if let Some(widget) = self.widgets.get_mut(id) {
            widget.enabled = false;
            true
        } else {
            false
        }
    }

    pub fn execute_lua_config(&self, lua_code: &str) -> Result<String, String> {
        match self.lua.load(lua_code).exec() {
            Ok(_) => Ok("Configuration executed successfully".to_string()),
            Err(e) => Err(format!("Lua error: {}", e)),
        }
    }

    pub fn get_enabled_widgets(&self) -> Vec<&Widget> {
        self.widgets.values().filter(|w| w.enabled).collect()
    }

    pub fn set_widget_position(&mut self, id: &str, x: i32, y: i32) -> bool {
        if let Some(widget) = self.widgets.get_mut(id) {
            widget.position.x = x;
            widget.position.y = y;
            true
        } else {
            false
        }
    }

    pub fn set_widget_size(&mut self, id: &str, width: u32, height: u32) -> bool {
        if let Some(widget) = self.widgets.get_mut(id) {
            if widget.size.resizable {
                widget.size.width = width;
                widget.size.height = height;
                true
            } else {
                false
            }
        } else {
            false
        }
    }
}
