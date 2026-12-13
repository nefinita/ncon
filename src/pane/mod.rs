//! Pane management: split tree, tabs, and layout
//!
//! Provides a Ghostty-style binary tree for pane splitting,
//! tab management, and layout calculation.

pub mod layout;
pub mod split_tree;
pub mod tab;

use crate::terminal::Terminal;

/// Unique identifier for a pane
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PaneId(pub u16);

/// Pixel rectangle for a pane's viewport
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PaneRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl PaneRect {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    /// Check if a pixel coordinate is within this rect
    pub fn contains(&self, px: f32, py: f32) -> bool {
        px >= self.x && px < self.x + self.width && py >= self.y && py < self.y + self.height
    }

    /// Grid size (cols, rows) that fits this rect at the given cell size.
    ///
    /// This is the single definition of "how big is a pane's terminal": the
    /// resize path and the new-tab path must agree, otherwise a terminal whose
    /// grid is taller than its rect draws its last row over whatever sits below
    /// (e.g. the tab bar) while the app inside believes it has that extra row.
    pub fn grid_size(&self, cell_w: f32, cell_h: f32) -> (usize, usize) {
        let cols = ((self.width / cell_w).floor() as usize).max(1);
        let rows = ((self.height / cell_h).floor() as usize).max(1);
        (cols, rows)
    }
}

/// Split direction
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Horizontal, // left | right
    Vertical,   // top / bottom
}

/// Navigation direction for moving between panes
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavDirection {
    Left,
    Right,
    Up,
    Down,
}

/// A single pane holding a terminal instance
pub struct Pane {
    #[allow(dead_code)]
    pub id: PaneId,
    pub terminal: Terminal,
    pub rect: PaneRect,
}

impl Pane {
    pub fn new(id: PaneId, terminal: Terminal, rect: PaneRect) -> Self {
        Self { id, terminal, rect }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_size_never_returns_zero() {
        assert_eq!(
            PaneRect::new(8.0, 8.0, 0.0, 0.0).grid_size(11.0, 30.0),
            (1, 1)
        );
    }

    #[test]
    fn tab_bar_starts_after_last_addressable_row() {
        // 1080p with 25px cells formerly left a 16px dead strip above the bar.
        for (height, cell_h, rows) in [(1080, 25.0, 42), (1080, 30.0, 35), (1440, 27.0, 52)] {
            let rect = layout::terminal_area(1920, height, cell_h, true);
            assert_eq!(rect.grid_size(11.0, cell_h), (173, rows));
            assert_eq!(rect.height, rows as f32 * cell_h);
            assert!(height as f32 - (rect.y + rect.height) >= cell_h);
        }
    }

    #[test]
    fn last_terminal_row_reaches_screen_bottom_without_tabs() {
        for (height, cell_h, rows) in [(1080, 25.0, 43), (1080, 30.0, 36), (1074, 25.0, 42)] {
            let rect = layout::terminal_area(1920, height, cell_h, false);
            assert_eq!(rect.grid_size(11.0, cell_h), (173, rows));
            assert_eq!(rect.y + rows as f32 * cell_h, height as f32);
        }
    }
}
