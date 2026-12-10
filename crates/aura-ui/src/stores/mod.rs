//! Domain stores conforming to AGENTS.md Layer A.

pub mod history_store;
pub mod layout_store;
pub mod session_store;
pub mod workspace_store;

pub use history_store::{
    HistoryDateBucket, HistoryStatusFilter, HistoryStore, MAX_HISTORY_ENTRIES,
};
pub use layout_store::{EditorTab, LayoutOrientation, LayoutStore, ResponseBodyMode, ResponseTab};
pub use session_store::{SessionStore, TabKind, WorkspaceTab};
pub use workspace_store::{
    ClipboardPayload, ContextMenuState, DragPlacement, SidebarDragState, WorkspaceCollectionState,
    WorkspaceStore, WorkspaceTreeNode,
};
