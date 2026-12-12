//! Asynchronous domain services conforming to AGENTS.md Layer B.

pub mod ai_discovery;
pub mod ai_service;
pub mod ai_tools;
pub mod execution_service;
pub mod format_service;
pub mod history_service;
pub mod response_bi_service;
pub mod response_data_service;
pub mod update_service;
pub mod workspace_service;

pub use ai_discovery::{
    discover_all, merge_discovery_into_preferences, AiDiscoveryResult, KNOWN_AI_CLIS,
};
pub use ai_service::{
    AiChatMessage, AiChatRole, AiContextSnapshot, AiResponse, AiService, AuraAgentAction,
    EnvVarDraft,
};
pub use ai_tools::{
    execute_read_tool, parse_tool_calls, AiReadOnlyContext, AiTabSummary, AiToolCall,
    AiToolTraceEntry, MAX_AI_TOOL_ROUNDS,
};

pub use execution_service::ExecutionService;
pub use format_service::{FormatService, ResponseLanguage};
pub use history_service::HistoryService;
pub use response_bi_service::{
    AggregationOp, BiSummary, ChartSeriesPoint, ChartType, ColumnSummary, ResponseBiService,
};
pub use response_data_service::{ResponseDataService, TableDataset, TreeNode, TreeNodeKind};
pub use update_service::{
    ReleaseInfo, UpdateCheckOutcome, UpdateService, CURRENT_VERSION, GITHUB_REPO,
};
pub use workspace_service::{WorkspaceDiskEvent, WorkspaceService};
