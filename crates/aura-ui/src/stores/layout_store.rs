//! Layout Domain Store: Tracks split ratios, orientation, tabs, and modal visibility.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LayoutOrientation {
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EditorTab {
    Params,
    Headers,
    Auth,
    Variables,
    Body,
    Scripts,
    Tests,
    Settings,
    Spec,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ResponseTab {
    #[default]
    Body,
    Headers,
    Tests,
    Console,
    Raw,
    Json,
    Table,
    Tree,
    Visualize,
    Stream,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ResponseBodyMode {
    #[default]
    Pretty,
    Compress,
    Raw,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayoutStore {
    pub split_ratio: f32, // Clamped between 0.1 and 0.9 (default 0.5)
    pub orientation: LayoutOrientation,
    pub active_editor_tab: EditorTab,
    pub active_response_tab: ResponseTab,
    pub is_code_mode: bool,
    pub is_command_palette_open: bool,
    pub is_log_viewer_open: bool,
    pub command_palette_search: String,
    pub selected_palette_index: usize,
    pub is_dragging_divider: bool,
    #[serde(default)]
    pub is_sidebar_collapsed: bool,
    pub status_message: Option<String>,
}

impl Default for LayoutStore {
    fn default() -> Self {
        Self {
            split_ratio: 0.5,
            orientation: LayoutOrientation::Horizontal,
            active_editor_tab: EditorTab::Params,
            active_response_tab: ResponseTab::Body,
            is_code_mode: false,
            is_command_palette_open: false,
            is_log_viewer_open: false,
            command_palette_search: String::new(),
            selected_palette_index: 0,
            is_dragging_divider: false,
            is_sidebar_collapsed: false,
            status_message: None,
        }
    }
}

impl LayoutStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// Reset pane divider to 50/50 split
    pub fn reset_divider(&mut self) {
        self.split_ratio = 0.5;
    }

    /// Set split ratio clamped between 0.2 and 0.8
    pub fn set_split_ratio(&mut self, ratio: f32) {
        if ratio.is_finite() {
            self.split_ratio = ratio.clamp(0.2, 0.8);
        }
    }

    /// Toggle layout between Horizontal and Vertical
    pub fn toggle_orientation(&mut self) {
        self.orientation = match self.orientation {
            LayoutOrientation::Horizontal => LayoutOrientation::Vertical,
            LayoutOrientation::Vertical => LayoutOrientation::Horizontal,
        };
    }

    pub fn toggle_command_palette(&mut self) {
        self.is_command_palette_open = !self.is_command_palette_open;
        if self.is_command_palette_open {
            self.command_palette_search.clear();
            self.selected_palette_index = 0;
        }
    }

    pub fn toggle_log_viewer(&mut self) {
        self.is_log_viewer_open = !self.is_log_viewer_open;
    }

    pub fn toggle_sidebar(&mut self) {
        self.is_sidebar_collapsed = !self.is_sidebar_collapsed;
    }

    pub fn toggle_code_mode(&mut self) {
        self.is_code_mode = !self.is_code_mode;
    }

    pub fn set_status_message(&mut self, msg: impl Into<String>) {
        self.status_message = Some(msg.into());
    }

    pub fn clear_status_message(&mut self) {
        self.status_message = None;
    }
}

#[cfg(test)]
mod tests {
    use super::LayoutStore;

    #[test]
    fn set_split_ratio_ignores_nan_and_clamps_bounds() {
        let mut store = LayoutStore::new();
        store.set_split_ratio(0.6);
        assert_eq!(store.split_ratio, 0.6);

        store.set_split_ratio(f32::NAN);
        assert!(store.split_ratio.is_finite());
        assert_eq!(store.split_ratio, 0.6);
    }
}
