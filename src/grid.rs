use serde::{Deserialize, Serialize};
use winapi::shared::windef::RECT;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct GridPosition {
    pub row: u32,
    pub col: u32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GridCell {
    pub position: GridPosition,
    pub rect: RECT,
    pub occupied: bool,
    pub window_hwnd: Option<isize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GridLayout {
    pub name: String,
    pub rows: u32,
    pub cols: u32,
    pub margin: i32,
    pub padding: i32,
}

pub struct GridSystem {
    pub current_layout: GridLayout,
    pub cells: HashMap<(u32, u32), GridCell>,
    pub screen_rect: RECT,
    pub layouts: HashMap<String, GridLayout>,
}

impl GridSystem {
    pub fn new() -> Self {
        let default_layout = GridLayout {
            name: "default".to_string(),
            rows: 3,
            cols: 4,
            margin: 10,
            padding: 5,
        };

        let mut layouts = HashMap::new();
        layouts.insert("default".to_string(), default_layout.clone());

        let mut system = Self {
            current_layout: default_layout,
            cells: HashMap::new(),
            screen_rect: RECT { left: 0, top: 0, right: 1920, bottom: 1080 },
            layouts,
        };

        system.update_screen_rect();
        system.generate_cells();
        system
    }

    pub fn update_screen_rect(&mut self) {
        self.screen_rect = crate::native::get_screen_rect();
    }

    pub fn generate_cells(&mut self) {
        self.cells.clear();
        
        let screen_width = self.screen_rect.right - self.screen_rect.left;
        let screen_height = self.screen_rect.bottom - self.screen_rect.top;
        
        let usable_width = screen_width - (2 * self.current_layout.margin);
        let usable_height = screen_height - (2 * self.current_layout.margin);
        
        let cell_width = (usable_width - ((self.current_layout.cols - 1) * self.current_layout.padding)) / self.current_layout.cols as i32;
        let cell_height = (usable_height - ((self.current_layout.rows - 1) * self.current_layout.padding)) / self.current_layout.rows as i32;

        for row in 0..self.current_layout.rows {
            for col in 0..self.current_layout.cols {
                let x = self.screen_rect.left + self.current_layout.margin + 
                       (col as i32 * (cell_width + self.current_layout.padding));
                let y = self.screen_rect.top + self.current_layout.margin + 
                       (row as i32 * (cell_height + self.current_layout.padding));

                let position = GridPosition { row, col, width: 1, height: 1 };
                let rect = RECT {
                    left: x,
                    top: y,
                    right: x + cell_width,
                    bottom: y + cell_height,
                };

                let cell = GridCell {
                    position,
                    rect,
                    occupied: false,
                    window_hwnd: None,
                };

                self.cells.insert((row, col), cell);
            }
        }
    }

    pub fn get_cell_rect(&self, position: GridPosition) -> Option<RECT> {
        if position.width == 1 && position.height == 1 {
            return self.cells.get(&(position.row, position.col)).map(|cell| cell.rect);
        }

        let start_cell = self.cells.get(&(position.row, position.col))?;
        let end_row = position.row + position.height - 1;
        let end_col = position.col + position.width - 1;
        let end_cell = self.cells.get(&(end_row, end_col))?;

        Some(RECT {
            left: start_cell.rect.left,
            top: start_cell.rect.top,
            right: end_cell.rect.right,
            bottom: end_cell.rect.bottom,
        })
    }

    pub fn find_best_position(&self, window_rect: &RECT) -> Option<GridPosition> {
        let mut best_match = None;
        let mut best_overlap = 0.0;

        for cell in self.cells.values() {
            if cell.occupied {
                continue;
            }

            let overlap = calculate_overlap_percentage(window_rect, &cell.rect);
            if overlap > best_overlap {
                best_overlap = overlap;
                best_match = Some(cell.position);
            }
        }

        best_match
    }

    pub fn occupy_cells(&mut self, position: GridPosition, hwnd: isize) {
        for row in position.row..position.row + position.height {
            for col in position.col..position.col + position.width {
                if let Some(cell) = self.cells.get_mut(&(row, col)) {
                    cell.occupied = true;
                    cell.window_hwnd = Some(hwnd);
                }
            }
        }
    }

    pub fn free_cells(&mut self, hwnd: isize) {
        for cell in self.cells.values_mut() {
            if cell.window_hwnd == Some(hwnd) {
                cell.occupied = false;
                cell.window_hwnd = None;
            }
        }
    }

    pub fn set_layout(&mut self, layout_name: &str) -> bool {
        if let Some(layout) = self.layouts.get(layout_name).cloned() {
            self.current_layout = layout;
            self.generate_cells();
            true
        } else {
            false
        }
    }

    pub fn add_layout(&mut self, layout: GridLayout) {
        self.layouts.insert(layout.name.clone(), layout);
    }

    pub fn get_available_positions(&self, width: u32, height: u32) -> Vec<GridPosition> {
        let mut positions = Vec::new();

        for row in 0..=(self.current_layout.rows - height) {
            for col in 0..=(self.current_layout.cols - width) {
                let mut can_fit = true;
                
                for r in row..row + height {
                    for c in col..col + width {
                        if let Some(cell) = self.cells.get(&(r, c)) {
                            if cell.occupied {
                                can_fit = false;
                                break;
                            }
                        }
                    }
                    if !can_fit {
                        break;
                    }
                }

                if can_fit {
                    positions.push(GridPosition { row, col, width, height });
                }
            }
        }

        positions
    }
}

fn calculate_overlap_percentage(rect1: &RECT, rect2: &RECT) -> f64 {
    let left = rect1.left.max(rect2.left);
    let top = rect1.top.max(rect2.top);
    let right = rect1.right.min(rect2.right);
    let bottom = rect1.bottom.min(rect2.bottom);

    if left >= right || top >= bottom {
        return 0.0;
    }

    let overlap_area = ((right - left) * (bottom - top)) as f64;
    let rect1_area = ((rect1.right - rect1.left) * (rect1.bottom - rect1.top)) as f64;
    
    if rect1_area == 0.0 {
        return 0.0;
    }

    overlap_area / rect1_area
}
