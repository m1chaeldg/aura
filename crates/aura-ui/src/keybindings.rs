//! Power User Ergonomics: Keyboard Shortcuts & Presets (VS Code, IntelliJ IDEA, Sublime Text).
//!
//! Provides customizable keymap profiles allowing developers to navigate the workspace,
//! execute requests, and control layout using their existing muscle memory.

use serde::{Deserialize, Serialize};

/// High-level actions that can be triggered via keyboard shortcuts
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Action {
    /// Send the active request (default: `Cmd/Ctrl + Enter`)
    SendRequest,
    /// Open the global command palette (default: `Cmd/Ctrl + P`)
    OpenCommandPalette,
    /// Close the command palette modal (default: `Escape`)
    CloseCommandPalette,
    /// Toggle the App/System Log Viewer (default: `Cmd/Ctrl + Shift + L`)
    ToggleLogViewer,
    /// Append a new untitled request tab (default: `Cmd/Ctrl + N` / `Cmd/Ctrl + T`)
    NewRequest,
    /// Close the active workspace tab (default: `Cmd/Ctrl + W`)
    CloseActiveTab,
    /// Toggle layout between Horizontal and Vertical (default: `Cmd/Ctrl + \`)
    ToggleLayout,
    /// Reset the pane divider to 50/50 split (default: `Cmd/Ctrl + R`)
    ResetDivider,
    /// Save the active request and clear dirty indicator (default: `Cmd/Ctrl + S`)
    SaveRequest,
    /// Switch to the next tab (default: `Ctrl + Tab`)
    NextTab,
    /// Switch to the previous tab (default: `Ctrl + Shift + Tab`)
    PrevTab,
    /// Move sidebar tree selection down (default: `Down`)
    TreeDown,
    /// Move sidebar tree selection up (default: `Up`)
    TreeUp,
    /// Expand selected sidebar folder (default: `Right`)
    TreeExpand,
    /// Collapse selected sidebar folder (default: `Left`)
    TreeCollapse,
    /// Open selected sidebar request (default: `Enter`)
    TreeOpen,
    /// Duplicate selected item (default: `Ctrl + D`)
    DuplicateItem,
    /// Copy selected item to clipboard (default: `Ctrl + C`)
    CopyItem,
    /// Paste clipboard item into selected target (default: `Ctrl + V`)
    PasteItem,
    /// Delete selected item from disk (default: `Delete`)
    DeleteItem,
    /// Rename selected item inline (default: `F2`)
    RenameItem,
}

impl Action {
    /// User-friendly title for the action
    pub fn title(&self) -> &'static str {
        match self {
            Self::SendRequest => "Send Request",
            Self::OpenCommandPalette => "Open Command Palette",
            Self::CloseCommandPalette => "Close Command Palette",
            Self::ToggleLogViewer => "Toggle System Log Viewer",
            Self::NewRequest => "New Request Tab",
            Self::CloseActiveTab => "Close Active Tab",
            Self::ToggleLayout => "Toggle Layout Orientation",
            Self::ResetDivider => "Reset Divider (50/50)",
            Self::SaveRequest => "Save Request",
            Self::NextTab => "Next Tab",
            Self::PrevTab => "Previous Tab",
            Self::TreeUp => "Navigate Tree Up",
            Self::TreeDown => "Navigate Tree Down",
            Self::TreeExpand => "Expand Selected Folder",
            Self::TreeCollapse => "Collapse Selected Folder",
            Self::TreeOpen => "Open Selected Request",
            Self::DuplicateItem => "Duplicate Item",
            Self::CopyItem => "Copy Item",
            Self::PasteItem => "Paste Item",
            Self::DeleteItem => "Delete Item",
            Self::RenameItem => "Rename Item",
        }
    }

    /// Short description of what the action does
    pub fn description(&self) -> &'static str {
        match self {
            Self::SendRequest => "Execute the currently active HTTP/gRPC/WebSocket request.",
            Self::OpenCommandPalette => "Search and run commands, requests, or settings quickly.",
            Self::CloseCommandPalette => "Dismiss the command palette or active modal overlay.",
            Self::ToggleLogViewer => "Show or hide the application and network log viewer.",
            Self::NewRequest => "Create a new untitled request tab.",
            Self::CloseActiveTab => "Close the currently focused request tab.",
            Self::ToggleLayout => "Switch request and response panes between horizontal and vertical.",
            Self::ResetDivider => "Reset the split pane divider back to an even 50/50 ratio.",
            Self::SaveRequest => "Save changes in the active request tab to disk.",
            Self::NextTab => "Switch focus to the next open request tab.",
            Self::PrevTab => "Switch focus to the previous open request tab.",
            Self::TreeUp => "Move selection up in the sidebar collection tree.",
            Self::TreeDown => "Move selection down in the sidebar collection tree.",
            Self::TreeExpand => "Expand the selected folder in the collection tree.",
            Self::TreeCollapse => "Collapse the selected folder in the collection tree.",
            Self::TreeOpen => "Open the selected request from the sidebar into a tab.",
            Self::DuplicateItem => "Duplicate the selected request or folder in the sidebar.",
            Self::CopyItem => "Copy the selected sidebar request or folder.",
            Self::PasteItem => "Paste the copied sidebar item into the selected folder.",
            Self::DeleteItem => "Delete the selected request or folder from disk.",
            Self::RenameItem => "Rename the selected request or folder inline.",
        }
    }

    /// Logical group for displaying shortcuts in Settings
    pub fn category(&self) -> &'static str {
        match self {
            Self::SendRequest
            | Self::SaveRequest
            | Self::NewRequest
            | Self::CloseActiveTab
            | Self::NextTab
            | Self::PrevTab => "Request & Tabs",
            Self::OpenCommandPalette
            | Self::CloseCommandPalette
            | Self::ToggleLogViewer
            | Self::ToggleLayout
            | Self::ResetDivider => "Layout & Views",
            Self::TreeUp
            | Self::TreeDown
            | Self::TreeExpand
            | Self::TreeCollapse
            | Self::TreeOpen
            | Self::DuplicateItem
            | Self::CopyItem
            | Self::PasteItem
            | Self::DeleteItem
            | Self::RenameItem => "Sidebar & Items",
        }
    }

    /// Returns `true` if this shortcut should trigger even when a text input or editor is focused.
    pub fn is_global(self) -> bool {
        matches!(
            self,
            Self::SendRequest
                | Self::OpenCommandPalette
                | Self::CloseCommandPalette
                | Self::ToggleLogViewer
                | Self::NewRequest
                | Self::CloseActiveTab
                | Self::ToggleLayout
                | Self::ResetDivider
                | Self::SaveRequest
                | Self::NextTab
                | Self::PrevTab
        )
    }
}

/// Supported keymap presets for popular IDEs and code editors
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum KeybindingPreset {
    #[default]
    VsCode,
    IntelliJ,
    SublimeText,
}

impl KeybindingPreset {
    /// All available keymap presets in display order.
    pub const ALL: [Self; 3] = [Self::VsCode, Self::IntelliJ, Self::SublimeText];

    /// Display name of the keymap preset
    pub fn name(&self) -> &'static str {
        match self {
            Self::VsCode => "Visual Studio Code",
            Self::IntelliJ => "IntelliJ IDEA",
            Self::SublimeText => "Sublime Text",
        }
    }

    /// Primary keyboard shortcut string for an action under this preset
    pub fn primary_shortcut(&self, action: Action) -> &'static str {
        match (self, action) {
            // VS Code keymap
            (Self::VsCode, Action::SendRequest) => "Ctrl+Enter",
            (Self::VsCode, Action::OpenCommandPalette) => "Ctrl+P",
            (Self::VsCode, Action::CloseCommandPalette) => "Escape",
            (Self::VsCode, Action::ToggleLogViewer) => "Ctrl+Shift+L",
            (Self::VsCode, Action::NewRequest) => "Ctrl+N",
            (Self::VsCode, Action::CloseActiveTab) => "Ctrl+W",
            (Self::VsCode, Action::ToggleLayout) => "Ctrl+\\",
            (Self::VsCode, Action::ResetDivider) => "Ctrl+R",
            (Self::VsCode, Action::SaveRequest) => "Ctrl+S",
            (Self::VsCode, Action::NextTab) => "Ctrl+Tab",
            (Self::VsCode, Action::PrevTab) => "Ctrl+Shift+Tab",

            // IntelliJ IDEA keymap
            (Self::IntelliJ, Action::SendRequest) => "Ctrl+Enter",
            (Self::IntelliJ, Action::OpenCommandPalette) => "Shift+Shift",
            (Self::IntelliJ, Action::CloseCommandPalette) => "Escape",
            (Self::IntelliJ, Action::ToggleLogViewer) => "Ctrl+Shift+L",
            (Self::IntelliJ, Action::NewRequest) => "Ctrl+Alt+Insert",
            (Self::IntelliJ, Action::CloseActiveTab) => "Ctrl+F4",
            (Self::IntelliJ, Action::ToggleLayout) => "Ctrl+\\",
            (Self::IntelliJ, Action::ResetDivider) => "Ctrl+R",
            (Self::IntelliJ, Action::SaveRequest) => "Ctrl+S",
            (Self::IntelliJ, Action::NextTab) => "Alt+Right",
            (Self::IntelliJ, Action::PrevTab) => "Alt+Left",

            // Sublime Text keymap
            (Self::SublimeText, Action::SendRequest) => "Ctrl+Enter",
            (Self::SublimeText, Action::OpenCommandPalette) => "Ctrl+Shift+P",
            (Self::SublimeText, Action::CloseCommandPalette) => "Escape",
            (Self::SublimeText, Action::ToggleLogViewer) => "Ctrl+Shift+L",
            (Self::SublimeText, Action::NewRequest) => "Ctrl+N",
            (Self::SublimeText, Action::CloseActiveTab) => "Ctrl+W",
            (Self::SublimeText, Action::ToggleLayout) => "Alt+Shift+2",
            (Self::SublimeText, Action::ResetDivider) => "Ctrl+R",
            (Self::SublimeText, Action::SaveRequest) => "Ctrl+S",
            (Self::SublimeText, Action::NextTab) => "Ctrl+PageDown",
            (Self::SublimeText, Action::PrevTab) => "Ctrl+PageUp",

            // Universal sidebar actions across all presets
            (_, Action::TreeUp) => "Up",
            (_, Action::TreeDown) => "Down",
            (_, Action::TreeExpand) => "Right",
            (_, Action::TreeCollapse) => "Left",
            (_, Action::TreeOpen) => "Enter",
            (_, Action::DuplicateItem) => "Ctrl+D",
            (_, Action::CopyItem) => "Ctrl+C",
            (_, Action::PasteItem) => "Ctrl+V",
            (_, Action::DeleteItem) => "Del",
            (_, Action::RenameItem) => "F2",
        }
    }

    /// Resolve an incoming key event into an action based on active preset rules
    pub fn resolve(&self, key: &str, ctrl_or_cmd: bool, shift: bool, alt: bool) -> Option<Action> {
        let k = key.to_lowercase();

        // Escape always closes command palette regardless of preset
        if k == "escape" {
            return Some(Action::CloseCommandPalette);
        }

        // Navigation and tree shortcuts without Ctrl/Cmd
        if !ctrl_or_cmd && !shift && !alt {
            match k.as_str() {
                "up" => return Some(Action::TreeUp),
                "down" => return Some(Action::TreeDown),
                "right" => return Some(Action::TreeExpand),
                "left" => return Some(Action::TreeCollapse),
                "enter" => return Some(Action::TreeOpen),
                "f2" => return Some(Action::RenameItem),
                "delete" | "del" => return Some(Action::DeleteItem),
                _ => {}
            }
        }

        // Shared universal shortcuts: Send Request (Ctrl+Enter), Save Request (Ctrl+S), Duplication & Clipboard
        if ctrl_or_cmd && !shift && !alt {
            match k.as_str() {
                "enter" => return Some(Action::SendRequest),
                "s" => return Some(Action::SaveRequest),
                "r" => return Some(Action::ResetDivider),
                "\\" => return Some(Action::ToggleLayout),
                "d" => return Some(Action::DuplicateItem),
                "c" => return Some(Action::CopyItem),
                "v" => return Some(Action::PasteItem),
                _ => {}
            }
        }

        // Preset-specific mappings
        match self {
            Self::VsCode => {
                if ctrl_or_cmd && !shift && !alt {
                    match k.as_str() {
                        "p" | "k" => Some(Action::OpenCommandPalette),
                        "n" | "t" => Some(Action::NewRequest),
                        "w" => Some(Action::CloseActiveTab),
                        "tab" => Some(Action::NextTab),
                        _ => None,
                    }
                } else if ctrl_or_cmd && shift && !alt {
                    match k.as_str() {
                        "l" => Some(Action::ToggleLogViewer),
                        "p" => Some(Action::OpenCommandPalette),
                        "tab" => Some(Action::PrevTab),
                        _ => None,
                    }
                } else {
                    None
                }
            }
            Self::IntelliJ => {
                if ctrl_or_cmd && shift && !alt {
                    match k.as_str() {
                        "a" => Some(Action::OpenCommandPalette),
                        "l" => Some(Action::ToggleLogViewer),
                        _ => None,
                    }
                } else if ctrl_or_cmd && !shift && !alt {
                    match k.as_str() {
                        "p" => Some(Action::OpenCommandPalette),
                        "n" => Some(Action::NewRequest),
                        "f4" | "w" => Some(Action::CloseActiveTab),
                        _ => None,
                    }
                } else if ctrl_or_cmd && alt && !shift && k == "insert" {
                    Some(Action::NewRequest)
                } else if alt && !ctrl_or_cmd && !shift {
                    match k.as_str() {
                        "right" => Some(Action::NextTab),
                        "left" => Some(Action::PrevTab),
                        _ => None,
                    }
                } else {
                    None
                }
            }
            Self::SublimeText => {
                if ctrl_or_cmd && shift && !alt {
                    match k.as_str() {
                        "p" => Some(Action::OpenCommandPalette),
                        "l" => Some(Action::ToggleLogViewer),
                        _ => None,
                    }
                } else if ctrl_or_cmd && !shift && !alt {
                    match k.as_str() {
                        "n" => Some(Action::NewRequest),
                        "w" => Some(Action::CloseActiveTab),
                        "pagedown" => Some(Action::NextTab),
                        "pageup" => Some(Action::PrevTab),
                        _ => None,
                    }
                } else if alt && shift && !ctrl_or_cmd && k == "2" {
                    Some(Action::ToggleLayout)
                } else {
                    None
                }
            }
        }
    }

    /// OS-aware human-readable shortcut string for display in Settings
    pub fn display_shortcut(&self, action: Action) -> String {
        let raw = self.primary_shortcut(action);
        if cfg!(target_os = "macos") {
            raw.replace("Ctrl+", "Cmd+")
        } else {
            raw.to_string()
        }
    }

    /// List all mapped actions with their human-readable shortcut string
    pub fn all_shortcuts(&self) -> Vec<(Action, &'static str)> {
        vec![
            (
                Action::SendRequest,
                self.primary_shortcut(Action::SendRequest),
            ),
            (
                Action::OpenCommandPalette,
                self.primary_shortcut(Action::OpenCommandPalette),
            ),
            (
                Action::ToggleLogViewer,
                self.primary_shortcut(Action::ToggleLogViewer),
            ),
            (
                Action::NewRequest,
                self.primary_shortcut(Action::NewRequest),
            ),
            (
                Action::CloseActiveTab,
                self.primary_shortcut(Action::CloseActiveTab),
            ),
            (
                Action::ToggleLayout,
                self.primary_shortcut(Action::ToggleLayout),
            ),
            (
                Action::ResetDivider,
                self.primary_shortcut(Action::ResetDivider),
            ),
            (
                Action::SaveRequest,
                self.primary_shortcut(Action::SaveRequest),
            ),
            (Action::NextTab, self.primary_shortcut(Action::NextTab)),
            (Action::PrevTab, self.primary_shortcut(Action::PrevTab)),
            (Action::TreeUp, self.primary_shortcut(Action::TreeUp)),
            (Action::TreeDown, self.primary_shortcut(Action::TreeDown)),
            (
                Action::TreeExpand,
                self.primary_shortcut(Action::TreeExpand),
            ),
            (
                Action::TreeCollapse,
                self.primary_shortcut(Action::TreeCollapse),
            ),
            (Action::TreeOpen, self.primary_shortcut(Action::TreeOpen)),
            (
                Action::DuplicateItem,
                self.primary_shortcut(Action::DuplicateItem),
            ),
            (Action::CopyItem, self.primary_shortcut(Action::CopyItem)),
            (Action::PasteItem, self.primary_shortcut(Action::PasteItem)),
            (
                Action::DeleteItem,
                self.primary_shortcut(Action::DeleteItem),
            ),
            (
                Action::RenameItem,
                self.primary_shortcut(Action::RenameItem),
            ),
        ]
    }
}
