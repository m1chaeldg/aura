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

/// Scripts & declarative assertions attached to a request or scope.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScriptConfig {
    #[serde(default)]
    pub pre_request: String,
    #[serde(default = "default_true")]
    pub pre_request_enabled: bool,
    #[serde(default)]
    pub post_response: String,
    #[serde(default = "default_true")]
    pub post_response_enabled: bool,
    #[serde(default)]
    pub tests: String,
    #[serde(default = "default_true")]
    pub tests_enabled: bool,
    #[serde(default)]
    pub assertions: Vec<crate::assertions::DeclarativeAssertion>,
}

impl Default for ScriptConfig {
    fn default() -> Self {
        Self {
            pre_request: String::new(),
            pre_request_enabled: true,
            post_response: String::new(),
            post_response_enabled: true,
            tests: String::new(),
            tests_enabled: true,
            assertions: Vec::new(),
        }
    }
}

impl ScriptConfig {
    /// Returns true if no scripts, assertions, or disabled script toggles are set.
    pub fn is_empty(&self) -> bool {
        self.pre_request.is_empty()
            && self.post_response.is_empty()
            && self.tests.is_empty()
            && self.assertions.is_empty()
            && self.pre_request_enabled
            && self.post_response_enabled
            && self.tests_enabled
    }
}

/// Inheritable configuration stored at Collection or Folder level (`settings.toml`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParentScopeConfig {
    #[serde(default, skip_serializing_if = "InheritableSettings::is_empty")]
    pub settings: InheritableSettings,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auth: Option<AuthConfig>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub headers: Vec<HeaderItem>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub variables: HashMap<String, String>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub disabled_variables: HashMap<String, String>,
    #[serde(default, skip_serializing_if = "ScriptConfig::is_empty")]
    pub scripts: ScriptConfig,
}

impl ParentScopeConfig {
    /// Returns true if every inheritable field is empty/default.
    pub fn is_empty(&self) -> bool {
        self.settings.is_empty()
            && self.auth.is_none()
            && self.headers.is_empty()
            && self.variables.is_empty()
            && self.disabled_variables.is_empty()
            && self.scripts.is_empty()
    }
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
    pub path_params: Vec<ParamItem>,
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
            path_params: Vec::new(),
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

    pub fn add_path_param(&mut self, key: impl Into<String>, value: impl Into<String>) {
        self.path_params.push(ParamItem::new(key, value));
    }

    pub fn remove_path_param(&mut self, index: usize) -> Option<ParamItem> {
        if index < self.path_params.len() {
            Some(self.path_params.remove(index))
        } else {
            None
        }
    }

    pub fn toggle_path_param(&mut self, index: usize) -> Option<bool> {
        if let Some(p) = self.path_params.get_mut(index) {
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

    /// Resolves `req` against top-down `ancestors` (`[Collection, OuterFolder, ..., InnerFolder]`)
    /// and `global` request settings.
    pub fn resolve_with_ancestors(
        req: &AuraRequest,
        ancestors: &[(SettingSource, &ParentScopeConfig)],
        global: &GlobalRequestSettings,
    ) -> (AuraRequest, ResolvedSettingSources) {
        let mut out = req.clone();

        // 1. Settings resolve bottom-up: Request -> InnerFolder -> ... -> Collection -> Global.
        let bottom_up_settings: Vec<(SettingSource, &InheritableSettings)> = ancestors
            .iter()
            .rev()
            .map(|(src, cfg)| (src.clone(), &cfg.settings))
            .collect();
        let (resolved_settings, setting_sources) = req
            .settings
            .resolve_with_sources(&bottom_up_settings, global);
        out.settings.verify_ssl = Some(resolved_settings.verify_ssl);
        out.settings.follow_redirects = Some(resolved_settings.follow_redirects);
        out.settings.max_redirects = Some(resolved_settings.max_redirects);
        out.settings.timeout_ms = Some(resolved_settings.timeout_ms);

        // 2. Auth resolves bottom-up when request inherits auth.
        if matches!(req.auth, AuthConfig::Inherit) && req.settings.inherit_auth {
            if let Some(inherited_auth) = ancestors.iter().rev().find_map(|(_, cfg)| {
                cfg.auth
                    .as_ref()
                    .filter(|a| !matches!(a, AuthConfig::Inherit))
            }) {
                out.auth = inherited_auth.clone();
            }
        }

        // 3. Enabled headers merge top-down; child overrides parent case-insensitively.
        let mut merged_headers: Vec<HeaderItem> = Vec::new();
        for (_, scope) in ancestors {
            merge_enabled_headers(&mut merged_headers, &scope.headers);
        }
        merge_enabled_headers(&mut merged_headers, &req.headers);
        out.headers = merged_headers;

        // 4. Enabled variables merge top-down; child overrides parent (exact key match).
        let mut merged_vars = HashMap::new();
        for (_, scope) in ancestors {
            for (k, v) in &scope.variables {
                if !scope.disabled_variables.contains_key(k) {
                    merged_vars.insert(k.clone(), v.clone());
                }
            }
        }
        for (k, v) in &req.variables {
            if !req.disabled_variables.contains_key(k) {
                merged_vars.insert(k.clone(), v.clone());
            }
        }
        out.variables = merged_vars;
        out.disabled_variables.clear();

        // 5. Enabled scripts concatenate top-down with section comments.
        let pre_request = merge_script_slot(
            ancestors
                .iter()
                .map(|(src, cfg)| {
                    (
                        src,
                        cfg.scripts.pre_request_enabled,
                        cfg.scripts.pre_request.as_str(),
                    )
                })
                .chain(std::iter::once((
                    &SettingSource::Request,
                    req.scripts.pre_request_enabled,
                    req.scripts.pre_request.as_str(),
                ))),
        );
        let post_response = merge_script_slot(
            ancestors
                .iter()
                .map(|(src, cfg)| {
                    (
                        src,
                        cfg.scripts.post_response_enabled,
                        cfg.scripts.post_response.as_str(),
                    )
                })
                .chain(std::iter::once((
                    &SettingSource::Request,
                    req.scripts.post_response_enabled,
                    req.scripts.post_response.as_str(),
                ))),
        );
        let tests = merge_script_slot(
            ancestors
                .iter()
                .map(|(src, cfg)| (src, cfg.scripts.tests_enabled, cfg.scripts.tests.as_str()))
                .chain(std::iter::once((
                    &SettingSource::Request,
                    req.scripts.tests_enabled,
                    req.scripts.tests.as_str(),
                ))),
        );

        // 6. Enabled declarative assertions append top-down.
        let mut merged_assertions = Vec::new();
        for (_, scope) in ancestors {
            merged_assertions.extend(
                scope
                    .scripts
                    .assertions
                    .iter()
                    .filter(|a| a.enabled)
                    .cloned(),
            );
        }
        merged_assertions.extend(req.scripts.assertions.iter().filter(|a| a.enabled).cloned());

        out.scripts = ScriptConfig {
            pre_request_enabled: !pre_request.is_empty(),
            pre_request,
            post_response_enabled: !post_response.is_empty(),
            post_response,
            tests_enabled: !tests.is_empty(),
            tests,
            assertions: merged_assertions,
        };

        (out, setting_sources)
    }
}

fn merge_enabled_headers(target: &mut Vec<HeaderItem>, incoming: &[HeaderItem]) {
    for h in incoming.iter().filter(|h| h.enabled) {
        if let Some(existing) = target
            .iter_mut()
            .find(|e| e.key.eq_ignore_ascii_case(&h.key))
        {
            *existing = h.clone();
        } else {
            target.push(h.clone());
        }
    }
}

fn merge_script_slot<'a>(
    segments: impl Iterator<Item = (&'a SettingSource, bool, &'a str)>,
) -> String {
    let active: Vec<(&SettingSource, &str)> = segments
        .filter(|(_, enabled, code)| *enabled && !code.trim().is_empty())
        .map(|(src, _, code)| (src, code))
        .collect();

    if active.is_empty() {
        return String::new();
    }
    if active.len() == 1 && matches!(active[0].0, SettingSource::Request) {
        return active[0].1.to_string();
    }

    active
        .into_iter()
        .map(|(src, code)| {
            let marker = match src {
                SettingSource::Collection(name) => format!("// --- Collection: {name} ---"),
                SettingSource::Folder(name) => format!("// --- Folder: {name} ---"),
                SettingSource::Request => "// --- Request ---".to_string(),
                SettingSource::Global => "// --- Global ---".to_string(),
            };
            format!("{marker}\n{}", code.trim_end())
        })
        .collect::<Vec<_>>()
        .join("\n\n")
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

    #[test]
    fn test_resolve_with_ancestors_full_hierarchy() {
        use crate::assertions::{AssertOperator, DeclarativeAssertion};

        let global = GlobalRequestSettings {
            verify_ssl: true,
            follow_redirects: true,
            max_redirects: 10,
            timeout_ms: 30_000,
        };

        let mut col_vars = HashMap::new();
        col_vars.insert(
            "base_url".to_string(),
            "https://col.example.com".to_string(),
        );
        col_vars.insert("shared".to_string(), "from_col".to_string());
        col_vars.insert("muted_var".to_string(), "should_not_appear".to_string());
        let mut col_disabled_vars = HashMap::new();
        col_disabled_vars.insert("muted_var".to_string(), "should_not_appear".to_string());

        let collection = ParentScopeConfig {
            settings: InheritableSettings {
                verify_ssl: Some(false),
                follow_redirects: None,
                max_redirects: Some(5),
                timeout_ms: Some(15_000),
            },
            auth: Some(AuthConfig::Bearer {
                token: "col-token".to_string(),
            }),
            headers: vec![
                HeaderItem::new("X-Trace", "col"),
                HeaderItem::new("X-Col-Only", "yes"),
                HeaderItem::disabled("X-Disabled-Col", "nope"),
            ],
            variables: col_vars,
            disabled_variables: col_disabled_vars,
            scripts: ScriptConfig {
                pre_request: "aura.variables.set('order', 'col');".to_string(),
                pre_request_enabled: true,
                post_response: "console.log('col-post');".to_string(),
                post_response_enabled: false, // disabled at collection level
                tests: "describe('col', () => {});".to_string(),
                tests_enabled: true,
                assertions: vec![
                    DeclarativeAssertion::new("res.status", AssertOperator::Eq, "200"),
                    DeclarativeAssertion {
                        enabled: false,
                        ..DeclarativeAssertion::new("res.status", AssertOperator::Eq, "404")
                    },
                ],
            },
        };

        let mut outer_vars = HashMap::new();
        outer_vars.insert("shared".to_string(), "from_outer".to_string());
        let outer_folder = ParentScopeConfig {
            settings: InheritableSettings {
                verify_ssl: None,
                follow_redirects: Some(false),
                max_redirects: None,
                timeout_ms: Some(8_000),
            },
            auth: Some(AuthConfig::Basic {
                username: "outer".to_string(),
                password: "pw".to_string(),
            }),
            headers: vec![
                HeaderItem::new("x-trace", "outer"), // overrides X-Trace case-insensitively
                HeaderItem::new("X-Outer", "1"),
            ],
            variables: outer_vars,
            disabled_variables: HashMap::new(),
            scripts: ScriptConfig {
                pre_request: "aura.variables.set('order', aura.variables.get('order') + '>outer');"
                    .to_string(),
                pre_request_enabled: true,
                post_response: "console.log('outer-post');".to_string(),
                post_response_enabled: true,
                tests: "describe('outer-disabled', () => {});".to_string(),
                tests_enabled: false,
                assertions: vec![DeclarativeAssertion::new(
                    "res.duration_ms",
                    AssertOperator::Lt,
                    "5000",
                )],
            },
        };

        let inner_folder = ParentScopeConfig {
            settings: InheritableSettings {
                verify_ssl: Some(true),
                follow_redirects: None,
                max_redirects: None,
                timeout_ms: None,
            },
            auth: None, // inherits from outer folder
            headers: vec![HeaderItem::new("X-Inner", "2")],
            variables: HashMap::new(),
            disabled_variables: HashMap::new(),
            scripts: ScriptConfig::default(),
        };

        let mut req = AuraRequest::new("Get", HttpMethod::GET, "{{base_url}}/items");
        req.settings.timeout_ms = Some(2_500);
        req.headers.push(HeaderItem::new("X-TRACE", "request"));
        req.headers.push(HeaderItem::disabled(
            "X-Col-Only",
            "disabled-override-ignored",
        ));
        req.variables
            .insert("shared".to_string(), "from_req".to_string());
        req.scripts = ScriptConfig {
            pre_request: "aura.variables.set('order', aura.variables.get('order') + '>req');"
                .to_string(),
            pre_request_enabled: true,
            post_response: "console.log('req-post');".to_string(),
            post_response_enabled: true,
            tests: "describe('req', () => {});".to_string(),
            tests_enabled: true,
            assertions: vec![DeclarativeAssertion::new(
                "res.body.ok",
                AssertOperator::Eq,
                "true",
            )],
        };

        let ancestors = [
            (SettingSource::Collection("API".to_string()), &collection),
            (SettingSource::Folder("Outer".to_string()), &outer_folder),
            (SettingSource::Folder("Inner".to_string()), &inner_folder),
        ];

        let (resolved, sources) = AuraRequest::resolve_with_ancestors(&req, &ancestors, &global);

        // Settings bottom-up: Request -> Inner -> Outer -> Collection -> Global
        assert_eq!(resolved.settings.verify_ssl, Some(true));
        assert_eq!(
            sources.verify_ssl,
            SettingSource::Folder("Inner".to_string())
        );
        assert_eq!(resolved.settings.follow_redirects, Some(false));
        assert_eq!(
            sources.follow_redirects,
            SettingSource::Folder("Outer".to_string())
        );
        assert_eq!(resolved.settings.max_redirects, Some(5));
        assert_eq!(
            sources.max_redirects,
            SettingSource::Collection("API".to_string())
        );
        assert_eq!(resolved.settings.timeout_ms, Some(2_500));
        assert_eq!(sources.timeout_ms, SettingSource::Request);

        // Auth bottom-up (Inner=None -> Outer=Basic)
        assert_eq!(
            resolved.auth,
            AuthConfig::Basic {
                username: "outer".to_string(),
                password: "pw".to_string(),
            }
        );

        // Headers: disabled col ignored; disabled child header doesn't clobber X-Col-Only; X-TRACE overrides case-insensitively
        assert_eq!(resolved.headers.len(), 4);
        assert_eq!(resolved.headers[0].key, "X-TRACE");
        assert_eq!(resolved.headers[0].value, "request");
        assert_eq!(resolved.headers[1].key, "X-Col-Only");
        assert_eq!(resolved.headers[2].key, "X-Outer");
        assert_eq!(resolved.headers[3].key, "X-Inner");

        // Variables: disabled col var ignored; child overrides parent
        assert_eq!(
            resolved.variables.get("base_url").map(String::as_str),
            Some("https://col.example.com")
        );
        assert_eq!(
            resolved.variables.get("shared").map(String::as_str),
            Some("from_req")
        );
        assert!(!resolved.variables.contains_key("muted_var"));

        // Scripts: concatenated top-down, disabled slots skipped
        assert!(resolved.scripts.pre_request_enabled);
        let col_pos = resolved
            .scripts
            .pre_request
            .find("Collection: API")
            .unwrap();
        let outer_pos = resolved.scripts.pre_request.find("Folder: Outer").unwrap();
        let req_pos = resolved
            .scripts
            .pre_request
            .find("--- Request ---")
            .unwrap();
        assert!(col_pos < outer_pos && outer_pos < req_pos);

        assert!(!resolved.scripts.post_response.contains("col-post"));
        assert!(resolved.scripts.post_response.contains("outer-post"));
        assert!(resolved.scripts.post_response.contains("req-post"));

        assert!(resolved.scripts.tests.contains("describe('col'"));
        assert!(!resolved.scripts.tests.contains("outer-disabled"));
        assert!(resolved.scripts.tests.contains("describe('req'"));

        // Declarative assertions: enabled only, top-down
        assert_eq!(resolved.scripts.assertions.len(), 3);
        assert_eq!(resolved.scripts.assertions[0].expression, "res.status");
        assert_eq!(resolved.scripts.assertions[1].expression, "res.duration_ms");
        assert_eq!(resolved.scripts.assertions[2].expression, "res.body.ok");

        // Auth override & inherit_auth = false
        let mut req_no_inherit = req.clone();
        req_no_inherit.settings.inherit_auth = false;
        let (res_no_inherit, _) =
            AuraRequest::resolve_with_ancestors(&req_no_inherit, &ancestors, &global);
        assert_eq!(res_no_inherit.auth, AuthConfig::Inherit);

        let mut req_none = req.clone();
        req_none.auth = AuthConfig::None;
        let (res_none, _) = AuraRequest::resolve_with_ancestors(&req_none, &ancestors, &global);
        assert_eq!(res_none.auth, AuthConfig::None);
    }

    #[test]
    fn test_script_config_legacy_deserialize_defaults_enabled_true() {
        let json = r#"{"pre_request":"console.log(1);","post_response":"","tests":""}"#;
        let parsed: ScriptConfig =
            serde_json::from_str(json).expect("deserialize legacy ScriptConfig");
        assert!(parsed.pre_request_enabled);
        assert!(parsed.post_response_enabled);
        assert!(parsed.tests_enabled);
    }
}
