//! Core `AuraRequest`, `RequestSettings`, and `ScriptConfig` models.

use super::{
    AuthConfig, BodyType, ClientCertificateConfig, FlowControl, GrpcConfig, HeaderItem, HttpMethod,
    ParamItem, ProxyConfig, RequestProtocol, WsMessageTemplate,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Inheritable network and execution settings for collections and folders.
/// Any `None` field inherits from the next parent up to `GlobalRequestSettings`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct InheritableSettings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verify_ssl: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub follow_redirects: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_redirects: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_ms: Option<u64>,
}

impl InheritableSettings {
    /// Returns true if all inheritable fields are `None` (no overrides set).
    pub fn is_empty(&self) -> bool {
        self.verify_ssl.is_none()
            && self.follow_redirects.is_none()
            && self.max_redirects.is_none()
            && self.timeout_ms.is_none()
    }
}

/// Global default request execution settings stored in user preferences.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GlobalRequestSettings {
    #[serde(default = "default_true")]
    pub verify_ssl: bool,
    #[serde(default = "default_true")]
    pub follow_redirects: bool,
    #[serde(default = "default_max_redirects")]
    pub max_redirects: usize,
    #[serde(default = "default_timeout")]
    pub timeout_ms: u64,
}

impl Default for GlobalRequestSettings {
    fn default() -> Self {
        Self {
            verify_ssl: true,
            follow_redirects: true,
            max_redirects: 10,
            timeout_ms: 0,
        }
    }
}

/// Indicates where an effective request setting value originated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingSource {
    Request,
    Folder(String),
    Collection(String),
    Global,
}

impl SettingSource {
    pub fn is_inherited(&self) -> bool {
        !matches!(self, Self::Request)
    }

    pub fn label(&self) -> String {
        match self {
            Self::Request => "Overridden".to_string(),
            Self::Folder(name) => format!("Inherited (Folder: {name})"),
            Self::Collection(name) => format!("Inherited (Collection: {name})"),
            Self::Global => "Inherited (Global)".to_string(),
        }
    }
}

/// Fully resolved concrete settings for request execution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedRequestSettings {
    pub verify_ssl: bool,
    pub follow_redirects: bool,
    pub max_redirects: usize,
    pub timeout_ms: u64,
}

/// Origin of each resolved setting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedSettingSources {
    pub verify_ssl: SettingSource,
    pub follow_redirects: SettingSource,
    pub max_redirects: SettingSource,
    pub timeout_ms: SettingSource,
}

/// Network and execution settings for a request.
/// `None` values for `verify_ssl`, `follow_redirects`, `max_redirects`, and `timeout_ms`
/// inherit from parent folders, parent collection, or global settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RequestSettings {
    #[serde(default = "default_true")]
    pub inherit_auth: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verify_ssl: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub follow_redirects: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_redirects: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_ms: Option<u64>,
    #[serde(default)]
    pub client_cert: Option<ClientCertificateConfig>,
    #[serde(default)]
    pub proxy: Option<ProxyConfig>,
}

fn default_true() -> bool {
    true
}
fn default_max_redirects() -> usize {
    10
}
fn default_timeout() -> u64 {
    0
}

impl Default for RequestSettings {
    fn default() -> Self {
        Self {
            inherit_auth: true,
            verify_ssl: None,
            follow_redirects: None,
            max_redirects: None,
            timeout_ms: None,
            client_cert: None,
            proxy: None,
        }
    }
}

impl RequestSettings {
    pub fn effective_verify_ssl(&self) -> bool {
        self.verify_ssl.unwrap_or(true)
    }

    pub fn effective_follow_redirects(&self) -> bool {
        self.follow_redirects.unwrap_or(true)
    }

    pub fn effective_max_redirects(&self) -> usize {
        self.max_redirects.unwrap_or(10)
    }

    pub fn effective_timeout_ms(&self) -> u64 {
        self.timeout_ms.unwrap_or(0)
    }

    /// Resolves settings by checking: Request -> `parents` (nearest first) -> `global`.
    pub fn resolve_with_sources(
        &self,
        parents: &[(SettingSource, &InheritableSettings)],
        global: &GlobalRequestSettings,
    ) -> (ResolvedRequestSettings, ResolvedSettingSources) {
        let (verify_ssl, verify_ssl_src) = resolve_field(
            self.verify_ssl,
            parents,
            |p| p.verify_ssl,
            global.verify_ssl,
        );
        let (follow_redirects, follow_redirects_src) = resolve_field(
            self.follow_redirects,
            parents,
            |p| p.follow_redirects,
            global.follow_redirects,
        );
        let (max_redirects, max_redirects_src) = resolve_field(
            self.max_redirects,
            parents,
            |p| p.max_redirects,
            global.max_redirects,
        );
        let (timeout_ms, timeout_ms_src) = resolve_field(
            self.timeout_ms,
            parents,
            |p| p.timeout_ms,
            global.timeout_ms,
        );

        (
            ResolvedRequestSettings {
                verify_ssl,
                follow_redirects,
                max_redirects,
                timeout_ms,
            },
            ResolvedSettingSources {
                verify_ssl: verify_ssl_src,
                follow_redirects: follow_redirects_src,
                max_redirects: max_redirects_src,
                timeout_ms: timeout_ms_src,
            },
        )
    }

    /// Resolves settings by checking: Request -> `parents` (nearest first) -> `global`.
    pub fn resolve(
        &self,
        parents: &[&InheritableSettings],
        global: &GlobalRequestSettings,
    ) -> ResolvedRequestSettings {
        ResolvedRequestSettings {
            verify_ssl: self
                .verify_ssl
                .or_else(|| parents.iter().find_map(|p| p.verify_ssl))
                .unwrap_or(global.verify_ssl),
            follow_redirects: self
                .follow_redirects
                .or_else(|| parents.iter().find_map(|p| p.follow_redirects))
                .unwrap_or(global.follow_redirects),
            max_redirects: self
                .max_redirects
                .or_else(|| parents.iter().find_map(|p| p.max_redirects))
                .unwrap_or(global.max_redirects),
            timeout_ms: self
                .timeout_ms
                .or_else(|| parents.iter().find_map(|p| p.timeout_ms))
                .unwrap_or(global.timeout_ms),
        }
    }
}

fn resolve_field<T: Copy>(
    req_val: Option<T>,
    parents: &[(SettingSource, &InheritableSettings)],
    extract: impl Fn(&InheritableSettings) -> Option<T>,
    global_val: T,
) -> (T, SettingSource) {
    if let Some(v) = req_val {
        return (v, SettingSource::Request);
    }
    for (src, parent) in parents {
        if let Some(v) = extract(parent) {
            return (v, src.clone());
        }
    }
    (global_val, SettingSource::Global)
}

/// Scripts & declarative assertions attached to a request.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScriptConfig {
    #[serde(default)]
    pub pre_request: String,
    #[serde(default)]
    pub post_response: String,
    #[serde(default)]
    pub tests: String,
    #[serde(default)]
    pub assertions: Vec<crate::assertions::DeclarativeAssertion>,
}

/// Core Aura Request representation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuraRequest {
    pub id: String,
    pub name: String,
    pub method: HttpMethod,
    pub url: String,
    #[serde(default)]
    pub protocol: RequestProtocol,
    #[serde(default)]
    pub params: Vec<ParamItem>,
    #[serde(default)]
    pub headers: Vec<HeaderItem>,
    #[serde(default)]
    pub variables: HashMap<String, String>,
    #[serde(default)]
    pub disabled_variables: HashMap<String, String>,
    #[serde(default)]
    pub body: BodyType,
    #[serde(default)]
    pub auth: AuthConfig,
    #[serde(default)]
    pub scripts: ScriptConfig,
    #[serde(default)]
    pub settings: RequestSettings,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub grpc: Option<GrpcConfig>,
    #[serde(default)]
    pub ws_templates: Vec<WsMessageTemplate>,
    #[serde(default)]
    pub flow: Option<FlowControl>,
    #[serde(default)]
    pub extractors: Vec<crate::extractors::NativeExtractor>,
}

impl AuraRequest {
    pub fn new(name: impl Into<String>, method: HttpMethod, url: impl Into<String>) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name: name.into(),
            method,
            url: url.into(),
            protocol: RequestProtocol::Http,
            params: Vec::new(),
            headers: Vec::new(),
            variables: HashMap::new(),
            disabled_variables: HashMap::new(),
            body: BodyType::None,
            auth: AuthConfig::default(),
            scripts: ScriptConfig::default(),
            settings: RequestSettings::default(),
            description: None,
            grpc: None,
            ws_templates: Vec::new(),
            flow: None,
            extractors: Vec::new(),
        }
    }

    pub fn add_header(&mut self, key: impl Into<String>, value: impl Into<String>) {
        self.headers.push(HeaderItem::new(key, value));
    }

    pub fn remove_header(&mut self, index: usize) -> Option<HeaderItem> {
        if index < self.headers.len() {
            Some(self.headers.remove(index))
        } else {
            None
        }
    }

    pub fn toggle_header(&mut self, index: usize) -> Option<bool> {
        if let Some(h) = self.headers.get_mut(index) {
            h.enabled = !h.enabled;
            Some(h.enabled)
        } else {
            None
        }
    }

    pub fn add_param(&mut self, key: impl Into<String>, value: impl Into<String>) {
        self.params.push(ParamItem::new(key, value));
    }

    pub fn remove_param(&mut self, index: usize) -> Option<ParamItem> {
        if index < self.params.len() {
            Some(self.params.remove(index))
        } else {
            None
        }
    }

    pub fn toggle_param(&mut self, index: usize) -> Option<bool> {
        if let Some(p) = self.params.get_mut(index) {
            p.enabled = !p.enabled;
            Some(p.enabled)
        } else {
            None
        }
    }

    pub fn set_body(&mut self, body: BodyType) {
        self.body = body;
    }

    pub fn set_auth(&mut self, auth: AuthConfig) {
        self.auth = auth;
    }
}

impl Default for AuraRequest {
    fn default() -> Self {
        Self::new("New Request", HttpMethod::GET, "")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_settings_inheritance_per_field_precedence() {
        let global = GlobalRequestSettings {
            verify_ssl: true,
            follow_redirects: true,
            max_redirects: 10,
            timeout_ms: 30_000,
        };
        let collection = InheritableSettings {
            verify_ssl: Some(false),
            follow_redirects: None,
            max_redirects: Some(5),
            timeout_ms: None,
        };
        let req_settings = RequestSettings {
            inherit_auth: true,
            verify_ssl: None,
            follow_redirects: Some(false),
            max_redirects: None,
            timeout_ms: Some(1500),
            client_cert: None,
            proxy: None,
        };

        let chain = [(SettingSource::Collection("API".to_string()), &collection)];
        let (resolved, sources) = req_settings.resolve_with_sources(&chain, &global);

        assert!(!resolved.verify_ssl);
        assert_eq!(
            sources.verify_ssl,
            SettingSource::Collection("API".to_string())
        );

        assert!(!resolved.follow_redirects);
        assert_eq!(sources.follow_redirects, SettingSource::Request);

        assert_eq!(resolved.max_redirects, 5);
        assert_eq!(
            sources.max_redirects,
            SettingSource::Collection("API".to_string())
        );

        assert_eq!(resolved.timeout_ms, 1500);
        assert_eq!(sources.timeout_ms, SettingSource::Request);

        // When collection also leaves everything None, falls back to Global
        let empty_req = RequestSettings::default();
        let (res2, src2) = empty_req.resolve_with_sources(&[], &global);
        assert_eq!(res2.timeout_ms, 30_000);
        assert_eq!(src2.timeout_ms, SettingSource::Global);
        assert_eq!(src2.verify_ssl, SettingSource::Global);
    }
}
