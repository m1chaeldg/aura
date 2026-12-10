//! Domain data models for Aura API Client.

pub mod auth;
pub mod file_format;
pub mod flow;
pub mod history;
pub mod http;
pub mod protocol;
pub mod request;
pub mod response;
pub mod workspace;

pub use auth::{AuthConfig, ClientCertificateConfig, ProxyConfig, ProxyMode, ProxyProtocol};
pub use file_format::{AuraFileRequest, ScriptHooks, Settings};
pub use flow::{pick_weighted_index, FlowControl, ThinkTimeConfig};
pub use history::{truncate_response_body, HistoryEntry, MAX_HISTORY_BODY_BYTES};
pub use http::{BodyType, HeaderItem, HttpMethod, MultipartField, MultipartPart, ParamItem};
pub use protocol::{GrpcConfig, RequestProtocol, SseEvent, StreamMessage, WsMessageTemplate};
pub use request::{
    AuraRequest, GlobalRequestSettings, InheritableSettings, ParentScopeConfig, RequestSettings,
    ResolvedRequestSettings, ResolvedSettingSources, ScriptConfig, SettingSource,
};
pub use response::{
    AssertionResult, AuraResponse, ConsoleMessage, ExecutionReport, RequestTimingBreakdown,
    ScriptError, TestAssertion,
};
pub use workspace::{
    Collection, CollectionMeta, Environment, EnvironmentProfile, Folder, VariableItem,
    VariableValue, Workspace, WorkspaceManifest,
};
