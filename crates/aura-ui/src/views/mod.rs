//! Modular GPUI presentation components adhering to AGENTS.md Layer C.

pub mod ai_assistant_view;
pub mod command_palette_view;
pub mod context_menu_view;
pub mod log_viewer_view;
pub mod request_editor_view;
pub mod request_header_view;
pub mod response_pane_view;
pub mod sidebar_view;
pub mod split_resizer_view;
pub mod tab_bar_view;
pub mod tab_context_menu_view;
pub mod workspace_view;

pub use ai_assistant_view::{AiAssistantAction, AiAssistantView};
pub use command_palette_view::CommandPaletteView;
pub use context_menu_view::{ContextMenuView, SidebarMenuAction};
pub use log_viewer_view::LogViewerView;
pub use request_editor_view::{RequestEditorAction, RequestEditorView};
pub use request_header_view::RequestHeaderView;
pub use response_pane_view::{ResponsePaneAction, ResponsePaneView};
pub use sidebar_view::{SidebarEnvAction, SidebarHistoryAction, SidebarView};
pub use split_resizer_view::SplitResizerView;
pub use tab_bar_view::TabBarView;
pub use tab_context_menu_view::{TabContextMenuView, TabMenuAction};
pub use workspace_view::AuraWorkspaceView;
