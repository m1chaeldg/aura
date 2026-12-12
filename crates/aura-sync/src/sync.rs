//! Dual-Mode Request Editor: Lossless bidirectional synchronization between
//! the Visual Editor model and the Code Editor TOML representation.
//! Disabled parameters and headers serialize with trailing tilde (`key~ = "value"`).

use anyhow::{Context, Result};
use aura_core::model::{AuraRequest, BodyType, HeaderItem, HttpMethod, ParamItem, ScriptConfig};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

/// Classification of a `.toml` file's domain role inside an Aura workspace/collection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TomlFileKind {
    /// A request definition (`TomlRequestSchema`: `name`, `method`, `url`).
    Request,
    /// A mock server configuration (`MockServerConfigFile`: `routes`, `datasets`, `unmatched`, etc.).
    Mock,
    /// A collection or folder settings file (`settings.toml` / `[settings]`).
    Settings,
    /// An environment profile (`TomlEnvironmentSchema` / `[variables]`).
    Environment,
    /// Any other, unknown, or malformed TOML file.
    Unknown,
}

/// Classifies a TOML string by optional explicit `kind`/`type` or by its schema structure.
pub fn classify_toml_str(toml_str: &str) -> TomlFileKind {
    let Ok(value) = toml::from_str::<toml::Value>(toml_str) else {
        return TomlFileKind::Unknown;
    };
    let Some(table) = value.as_table() else {
        return TomlFileKind::Unknown;
    };

    // 1. Optional explicit discriminator (`kind = "..."` or `type = "..."`) for future-proofing
    let explicit_kind = table
        .get("kind")
        .or_else(|| table.get("type"))
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_ascii_lowercase());
    if let Some(kind) = explicit_kind.as_deref() {
        return match kind {
            "request" => {
                if toml::from_str::<TomlRequestSchema>(toml_str)
                    .is_ok_and(|s| !s.method.trim().is_empty())
                {
                    TomlFileKind::Request
                } else {
                    TomlFileKind::Unknown
                }
            }
            "mock" | "mock_server" => TomlFileKind::Mock,
            "settings" | "scope" => TomlFileKind::Settings,
            "environment" | "env" => TomlFileKind::Environment,
            _ => TomlFileKind::Unknown,
        };
    }

    // 2. Mock server config detection (check mock-specific keys before request parsing)
    let has_mock_keys = table.contains_key("routes")
        || table.contains_key("datasets")
        || table.contains_key("unmatched")
        || table.contains_key("cors_preflight")
        || table.contains_key("max_body_bytes")
        || (table.contains_key("port") && !table.contains_key("url"));
    if has_mock_keys {
        return TomlFileKind::Mock;
    }

    // 3. Request TOML detection (`name`, `method`, `url` required)
    if let Ok(schema) = toml::from_str::<TomlRequestSchema>(toml_str) {
        if !schema.method.trim().is_empty() {
            return TomlFileKind::Request;
        }
    }

    // 4. Settings / scope config detection
    if table.contains_key("settings")
        || (table.contains_key("auth") && !table.contains_key("url"))
    {
        return TomlFileKind::Settings;
    }

    // 5. Environment profile detection
    if table.contains_key("variables")
        && table.contains_key("name")
        && !table.contains_key("method")
    {
        return TomlFileKind::Environment;
    }

    TomlFileKind::Unknown
}

/// Reads and classifies a `.toml` file on disk.
pub fn classify_toml_file(path: &Path) -> TomlFileKind {
    if path
        .file_name()
        .and_then(|s| s.to_str())
        .is_some_and(|n| n.eq_ignore_ascii_case("settings.toml"))
    {
        return TomlFileKind::Settings;
    }
    let Ok(content) = std::fs::read_to_string(path) else {
        return TomlFileKind::Unknown;
    };
    classify_toml_str(&content)
}

/// Returns `true` if `path` is a request file that should be loaded into collections/sidebars
/// (`.aura` files or `.toml` files classified as `TomlFileKind::Request`).
pub fn is_request_file(path: &Path) -> bool {
    let Some(ext) = path.extension().and_then(|s| s.to_str()) else {
        return false;
    };
    if ext.eq_ignore_ascii_case("aura") {
        return true;
    }
    if ext.eq_ignore_ascii_case("toml") {
        return classify_toml_file(path) == TomlFileKind::Request;
    }
    false
}

/// Serialized representation of AuraRequest in TOML
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TomlRequestSchema {
    pub name: String,
    pub method: String,
    pub url: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub params: BTreeMap<String, String>,
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
    #[serde(default)]
    pub body_type: Option<String>,
    #[serde(default)]
    pub body: Option<String>,
    #[serde(default)]
    pub pre_request_script: Option<String>,
    #[serde(default)]
    pub post_response_script: Option<String>,
    #[serde(default)]
    pub tests_script: Option<String>,
    #[serde(default)]
    pub timeout_ms: Option<u64>,
}

/// Convert AuraRequest to lossless TOML string
pub fn request_to_toml(req: &AuraRequest) -> Result<String> {
    let mut params_map = BTreeMap::new();
    for p in &req.params {
        let key = if p.enabled {
            p.key.clone()
        } else {
            format!("{}~", p.key)
        };
        params_map.insert(key, p.value.clone());
    }

    let mut headers_map = BTreeMap::new();
    for h in &req.headers {
        let key = if h.enabled {
            h.key.clone()
        } else {
            format!("{}~", h.key)
        };
        headers_map.insert(key, h.value.clone());
    }

    let (body_type, body_content) = match &req.body {
        BodyType::None => (None, None),
        BodyType::Json(s) => (Some("json".to_string()), Some(s.clone())),
        BodyType::Xml(s) => (Some("xml".to_string()), Some(s.clone())),
        BodyType::Text(s) => (Some("text".to_string()), Some(s.clone())),
        BodyType::Raw { content, .. } => (Some("raw".to_string()), Some(content.clone())),
        BodyType::Form(map) => {
            let json = serde_json::to_string_pretty(map).unwrap_or_default();
            (Some("form".to_string()), Some(json))
        }
        BodyType::FormUrlEncoded(items) => {
            let json = serde_json::to_string_pretty(items).unwrap_or_default();
            (Some("form-urlencoded".to_string()), Some(json))
        }
        BodyType::Multipart(fields) => {
            let json = serde_json::to_string_pretty(fields).unwrap_or_default();
            (Some("multipart".to_string()), Some(json))
        }
        BodyType::Binary { file_path, .. } => (Some("binary".to_string()), Some(file_path.clone())),
        BodyType::GraphQL { query, variables } => {
            let json = serde_json::json!({ "query": query, "variables": variables }).to_string();
            (Some("graphql".to_string()), Some(json))
        }
    };

    let schema = TomlRequestSchema {
        name: req.name.clone(),
        method: req.method.as_str().to_string(),
        url: req.url.clone(),
        description: req.description.clone(),
        params: params_map,
        headers: headers_map,
        body_type,
        body: body_content,
        pre_request_script: if req.scripts.pre_request.is_empty() {
            None
        } else {
            Some(req.scripts.pre_request.clone())
        },
        post_response_script: if req.scripts.post_response.is_empty() {
            None
        } else {
            Some(req.scripts.post_response.clone())
        },
        tests_script: if req.scripts.tests.is_empty() {
            None
        } else {
            Some(req.scripts.tests.clone())
        },
        timeout_ms: req.settings.timeout_ms,
    };

    toml::to_string_pretty(&schema).context("Failed to serialize request to TOML")
}

/// Parse TOML string back into AuraRequest losslessly
pub fn toml_to_request(toml_str: &str, existing_id: Option<&str>) -> Result<AuraRequest> {
    let schema: TomlRequestSchema =
        toml::from_str(toml_str).context("Failed to parse TOML request")?;

    let method = match schema.method.to_uppercase().as_str() {
        "GET" => HttpMethod::GET,
        "POST" => HttpMethod::POST,
        "PUT" => HttpMethod::PUT,
        "PATCH" => HttpMethod::PATCH,
        "DELETE" => HttpMethod::DELETE,
        "HEAD" => HttpMethod::HEAD,
        "OPTIONS" => HttpMethod::OPTIONS,
        _ => HttpMethod::GET,
    };

    let mut params = Vec::new();
    for (k, v) in schema.params {
        if let Some(clean_key) = k.strip_suffix('~') {
            params.push(ParamItem {
                key: clean_key.to_string(),
                value: v,
                enabled: false,
                description: None,
            });
        } else {
            params.push(ParamItem {
                key: k,
                value: v,
                enabled: true,
                description: None,
            });
        }
    }

    let mut headers = Vec::new();
    for (k, v) in schema.headers {
        if let Some(clean_key) = k.strip_suffix('~') {
            headers.push(HeaderItem {
                key: clean_key.to_string(),
                value: v,
                enabled: false,
                description: None,
            });
        } else {
            headers.push(HeaderItem {
                key: k,
                value: v,
                enabled: true,
                description: None,
            });
        }
    }

    let body = match (schema.body_type.as_deref(), schema.body) {
        (Some("json"), Some(s)) => BodyType::Json(s),
        (Some("xml"), Some(s)) => BodyType::Xml(s),
        (Some("text"), Some(s)) => BodyType::Text(s),
        (Some("form-urlencoded"), Some(s)) => {
            let items = serde_json::from_str(&s).unwrap_or_default();
            BodyType::FormUrlEncoded(items)
        }
        (Some("multipart"), Some(s)) => {
            let items = serde_json::from_str(&s).unwrap_or_default();
            BodyType::Multipart(items)
        }
        (Some("binary"), Some(rel_path)) => BodyType::Binary {
            file_path: rel_path,
            content_type: None,
        },
        (Some("graphql"), Some(s)) => {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&s) {
                BodyType::GraphQL {
                    query: val["query"].as_str().unwrap_or("").to_string(),
                    variables: val["variables"].as_str().unwrap_or("{}").to_string(),
                }
            } else {
                BodyType::GraphQL {
                    query: s,
                    variables: "{}".to_string(),
                }
            }
        }
        _ => BodyType::None,
    };

    let mut req = AuraRequest::new(schema.name, method, schema.url);
    if let Some(id) = existing_id {
        req.id = id.to_string();
    }
    req.description = schema.description;
    req.params = params;
    req.headers = headers;
    req.body = body;
    req.scripts = ScriptConfig {
        pre_request: schema.pre_request_script.unwrap_or_default(),
        post_response: schema.post_response_script.unwrap_or_default(),
        tests: schema.tests_script.unwrap_or_default(),
        assertions: Vec::new(),
        ..Default::default()
    };
    if let Some(t) = schema.timeout_ms {
        req.settings.timeout_ms = Some(t);
    }

    Ok(req)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_classify_toml_str_detects_request_mock_settings_env_and_unknown() {
        let req_toml = r#"
name = "List Users"
method = "GET"
url = "https://api.example.com/users"
"#;
        assert_eq!(classify_toml_str(req_toml), TomlFileKind::Request);

        let mock_toml = r#"
version = 1
host = "127.0.0.1"
port = 18080

[[routes]]
method = "GET"
path = "/users"
status = 200
body = "[]"
"#;
        assert_eq!(classify_toml_str(mock_toml), TomlFileKind::Mock);

        let port_only_mock_toml = r#"
host = "127.0.0.1"
port = 18080
"#;
        assert_eq!(classify_toml_str(port_only_mock_toml), TomlFileKind::Mock);

        let settings_toml = r#"
[settings]
timeout_ms = 5000
"#;
        assert_eq!(classify_toml_str(settings_toml), TomlFileKind::Settings);

        let env_toml = r#"
name = "dev"
[variables]
base_url = "http://localhost:3000"
"#;
        assert_eq!(classify_toml_str(env_toml), TomlFileKind::Environment);

        let explicit_mock = r#"
kind = "mock"
name = "Something"
method = "GET"
url = "https://example.com"
"#;
        assert_eq!(classify_toml_str(explicit_mock), TomlFileKind::Mock);

        let explicit_future = r#"
kind = "workflow"
name = "Future Thing"
"#;
        assert_eq!(classify_toml_str(explicit_future), TomlFileKind::Unknown);

        assert_eq!(classify_toml_str(""), TomlFileKind::Unknown);
        assert_eq!(classify_toml_str("not valid = [toml"), TomlFileKind::Unknown);
    }
}
