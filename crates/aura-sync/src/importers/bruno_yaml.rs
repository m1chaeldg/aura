//! Bruno OpenCollection YAML importer (`opencollection.yml`, `collection.yml`,
//! `folder.yml`, request `*.yml`/`*.yaml`, and `environments/*.yml`/`*.yaml`).

use anyhow::{anyhow, Context, Result};
use aura_core::assertions::parse_assertion_kv;
use aura_core::model::{
    AuraRequest, AuthConfig, BodyType, Collection, EnvironmentProfile, HeaderItem, HttpMethod,
    MultipartPart, ParamItem, RequestProtocol, VariableItem,
};
use serde_yml::Value;
use std::collections::{HashMap, HashSet};

use super::bruno::BrunoImportResult;

/// Result of parsing a standalone Bruno OpenCollection YAML document.
#[derive(Debug, Clone)]
pub enum BrunoYamlDocument {
    Request(AuraRequest),
    Environment(EnvironmentProfile),
    Collection(BrunoImportResult),
}

/// Returns `true` if `content` looks like a Bruno OpenCollection YAML document
/// rather than a `.bru` block file, JSON, or cURL command.
pub fn is_bruno_yaml(content: &str) -> bool {
    let trimmed = content.trim();
    if trimmed.is_empty() || trimmed.starts_with('{') || trimmed.starts_with('[') {
        return false;
    }
    let Ok(val) = serde_yml::from_str::<Value>(trimmed) else {
        return false;
    };
    let Some(map) = val.as_mapping() else {
        return false;
    };
    has_key(map, "opencollection")
        || has_key(map, "info")
        || has_key(map, "http")
        || has_key(map, "graphql")
        || has_key(map, "grpc")
        || has_key(map, "websocket")
        || has_key(map, "variables")
}

/// Parses a standalone Bruno YAML document (request, environment, or collection metadata).
pub fn parse_bruno_yaml_document(
    content: &str,
    fallback_name: &str,
) -> Result<BrunoYamlDocument> {
    let val: Value =
        serde_yml::from_str(content).context("Invalid Bruno OpenCollection YAML syntax")?;
    let map = val
        .as_mapping()
        .ok_or_else(|| anyhow!("Expected a YAML mapping at root of Bruno document"))?;

    if has_key(map, "opencollection") {
        let meta = parse_collection_yaml_value(&val, fallback_name);
        let collection = Collection {
            id: uuid::Uuid::new_v4().to_string(),
            name: meta.name,
            auth: meta.auth,
            variables: meta.variables,
            requests: Vec::new(),
            folders: Vec::new(),
        };
        return Ok(BrunoYamlDocument::Collection(BrunoImportResult {
            collection,
            environments: Vec::new(),
        }));
    }

    if has_key(map, "variables")
        && !has_key(map, "http")
        && !has_key(map, "graphql")
        && !has_key(map, "grpc")
        && !has_key(map, "websocket")
        && !has_key(map, "info")
    {
        let env = parse_bruno_yaml_environment_value(fallback_name, &val);
        return Ok(BrunoYamlDocument::Environment(env));
    }

    let (req, _) = parse_bruno_yaml_request_with_seq_val(&val, fallback_name)?;
    Ok(BrunoYamlDocument::Request(req))
}

/// Parses a single Bruno OpenCollection YAML request file into an `AuraRequest`.
pub fn parse_bruno_yaml_request(content: &str, fallback_name: &str) -> Result<AuraRequest> {
    let (req, _) = parse_bruno_yaml_request_with_seq(content, fallback_name)?;
    Ok(req)
}

/// Parses a single Bruno OpenCollection YAML request file, returning `(AuraRequest, Option<seq>)`.
pub(crate) fn parse_bruno_yaml_request_with_seq(
    content: &str,
    fallback_name: &str,
) -> Result<(AuraRequest, Option<usize>)> {
    let val: Value =
        serde_yml::from_str(content).context("Invalid Bruno OpenCollection YAML request")?;
    parse_bruno_yaml_request_with_seq_val(&val, fallback_name)
}

/// Parses a Bruno YAML environment file (`environments/*.yml`).
pub fn parse_bruno_yaml_environment(fallback_name: &str, content: &str) -> Result<EnvironmentProfile> {
    let val: Value =
        serde_yml::from_str(content).context("Invalid Bruno YAML environment file")?;
    Ok(parse_bruno_yaml_environment_value(fallback_name, &val))
}

fn parse_bruno_yaml_environment_value(fallback_name: &str, val: &Value) -> EnvironmentProfile {
    let name = get_str(val, "name")
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| fallback_name.to_string());

    let mut variables = Vec::new();
    if let Some(vars) = get_seq(val, "variables") {
        for item in vars {
            if let Some(key) = get_str(item, "name").or_else(|| get_str(item, "key")) {
                let value = value_to_string(get_val(item, "value"));
                let enabled = parse_enabled_flag(item);
                let is_secret = get_bool(item, "secret").unwrap_or(false);
                variables.push(VariableItem {
                    key: key.to_string(),
                    value,
                    enabled,
                    is_secret,
                });
            }
        }
    }

    EnvironmentProfile {
        id: uuid::Uuid::new_v4().to_string(),
        name,
        variables,
    }
}

/// Metadata extracted from `opencollection.yml` or `collection.yml`.
pub(crate) struct CollectionYamlMeta {
    pub name: String,
    pub auth: AuthConfig,
    pub variables: HashMap<String, String>,
    pub ignored: HashSet<String>,
}

pub(crate) fn parse_collection_yaml(content: &str, fallback_name: &str) -> Result<CollectionYamlMeta> {
    let val: Value =
        serde_yml::from_str(content).context("Invalid Bruno collection YAML file")?;
    Ok(parse_collection_yaml_value(&val, fallback_name))
}

fn parse_collection_yaml_value(val: &Value, fallback_name: &str) -> CollectionYamlMeta {
    let name = get_val(val, "info")
        .and_then(|info| get_str(info, "name"))
        .or_else(|| get_str(val, "name"))
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| fallback_name.to_string());

    let req_section = get_val(val, "request");
    let auth = req_section
        .and_then(|r| get_val(r, "auth"))
        .or_else(|| get_val(val, "auth"))
        .map(parse_yaml_auth)
        .unwrap_or(AuthConfig::Inherit);

    let mut variables = HashMap::new();
    let vars_seq = req_section
        .and_then(|r| get_seq(r, "variables"))
        .or_else(|| get_seq(val, "variables"));
    if let Some(vars) = vars_seq {
        for item in vars {
            if let Some(key) = get_str(item, "name").or_else(|| get_str(item, "key")) {
                if parse_enabled_flag(item) {
                    variables.insert(key.to_string(), value_to_string(get_val(item, "value")));
                }
            }
        }
    }

    let mut ignored = HashSet::new();
    if let Some(ignore_seq) = get_val(val, "extensions")
        .and_then(|ext| get_val(ext, "bruno"))
        .and_then(|bruno| get_seq(bruno, "ignore"))
    {
        for entry in ignore_seq {
            if let Some(s) = entry.as_str() {
                ignored.insert(s.to_string());
            }
        }
    }

    CollectionYamlMeta {
        name,
        auth,
        variables,
        ignored,
    }
}

/// Metadata extracted from `folder.yml`.
pub(crate) struct FolderYamlMeta {
    pub name: Option<String>,
    pub seq: Option<usize>,
    pub auth: AuthConfig,
}

pub(crate) fn parse_folder_yaml(content: &str) -> Result<FolderYamlMeta> {
    let val: Value = serde_yml::from_str(content).context("Invalid Bruno folder.yml")?;
    let info = get_val(&val, "info");
    let name = info
        .and_then(|i| get_str(i, "name"))
        .or_else(|| get_str(&val, "name"))
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.trim().to_string());
    let seq = info
        .and_then(|i| get_u64(i, "seq"))
        .or_else(|| get_u64(&val, "seq"))
        .map(|n| n as usize);
    let auth = get_val(&val, "request")
        .and_then(|r| get_val(r, "auth"))
        .or_else(|| get_val(&val, "auth"))
        .map(parse_yaml_auth)
        .unwrap_or(AuthConfig::Inherit);

    Ok(FolderYamlMeta { name, seq, auth })
}

fn parse_bruno_yaml_request_with_seq_val(
    val: &Value,
    fallback_name: &str,
) -> Result<(AuraRequest, Option<usize>)> {
    let info = get_val(val, "info");
    let name = info
        .and_then(|i| get_str(i, "name"))
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| fallback_name.to_string());
    let seq = info.and_then(|i| get_u64(i, "seq")).map(|n| n as usize);
    let info_type = info
        .and_then(|i| get_str(i, "type"))
        .unwrap_or("http")
        .to_ascii_lowercase();

    let (protocol, proto_block) = match info_type.as_str() {
        "graphql" | "gql" => (
            RequestProtocol::Graphql,
            get_val(val, "graphql").or_else(|| get_val(val, "http")),
        ),
        "grpc" => (
            RequestProtocol::Grpc,
            get_val(val, "grpc").or_else(|| get_val(val, "http")),
        ),
        "websocket" | "ws" | "wss" => (
            RequestProtocol::Websocket,
            get_val(val, "websocket").or_else(|| get_val(val, "http")),
        ),
        _ => {
            if let Some(http) = get_val(val, "http") {
                (RequestProtocol::Http, Some(http))
            } else if let Some(gql) = get_val(val, "graphql") {
                (RequestProtocol::Graphql, Some(gql))
            } else if let Some(grpc) = get_val(val, "grpc") {
                (RequestProtocol::Grpc, Some(grpc))
            } else if let Some(ws) = get_val(val, "websocket") {
                (RequestProtocol::Websocket, Some(ws))
            } else {
                (RequestProtocol::Http, None)
            }
        }
    };

    let method = proto_block
        .and_then(|b| get_str(b, "method"))
        .map(parse_http_method)
        .unwrap_or(if protocol == RequestProtocol::Graphql {
            HttpMethod::POST
        } else {
            HttpMethod::GET
        });

    let url = proto_block
        .and_then(|b| get_str(b, "url"))
        .unwrap_or("")
        .to_string();

    let mut req = AuraRequest::new(name, method, url);
    req.protocol = protocol;

    if let Some(block) = proto_block {
        // Params (query & path)
        if let Some(params) = get_seq(block, "params") {
            for p in params {
                let Some(key) = get_str(p, "name").or_else(|| get_str(p, "key")) else {
                    continue;
                };
                let value = value_to_string(get_val(p, "value"));
                let enabled = parse_enabled_flag(p);
                let ptype = get_str(p, "type").unwrap_or("query");
                if ptype.eq_ignore_ascii_case("path") {
                    if enabled {
                        req.variables.insert(key.to_string(), value);
                    } else {
                        req.disabled_variables.insert(key.to_string(), value);
                    }
                } else {
                    req.params.push(ParamItem {
                        key: key.to_string(),
                        value,
                        enabled,
                        description: None,
                    });
                }
            }
        }

        // Headers (or gRPC metadata)
        let headers_seq = get_seq(block, "headers").or_else(|| get_seq(block, "metadata"));
        if let Some(headers) = headers_seq {
            for h in headers {
                let Some(key) = get_str(h, "name").or_else(|| get_str(h, "key")) else {
                    continue;
                };
                req.headers.push(HeaderItem {
                    key: key.to_string(),
                    value: value_to_string(get_val(h, "value")),
                    enabled: parse_enabled_flag(h),
                    description: None,
                });
            }
        }

        // Auth
        if let Some(auth_val) = get_val(block, "auth").or_else(|| get_val(val, "auth")) {
            req.auth = parse_yaml_auth(auth_val);
            if !matches!(req.auth, AuthConfig::Inherit) {
                req.settings.inherit_auth = false;
            }
        }

        // Body
        if let Some(body_val) = get_val(block, "body") {
            req.body = parse_yaml_body(body_val, protocol);
        }
    }

    // Runtime: variables, scripts, assertions
    if let Some(runtime) = get_val(val, "runtime") {
        if let Some(vars) = get_seq(runtime, "variables") {
            for v in vars {
                if let Some(key) = get_str(v, "name").or_else(|| get_str(v, "key")) {
                    let value = value_to_string(get_val(v, "value"));
                    if parse_enabled_flag(v) {
                        req.variables.insert(key.to_string(), value);
                    } else {
                        req.disabled_variables.insert(key.to_string(), value);
                    }
                }
            }
        }

        if let Some(scripts) = get_seq(runtime, "scripts") {
            for s in scripts {
                let stype = get_str(s, "type").unwrap_or("").to_ascii_lowercase();
                let code = get_str(s, "code").unwrap_or("").trim_end().to_string();
                match stype.as_str() {
                    "before-request" | "pre-request" | "req" => {
                        req.scripts.pre_request = code;
                    }
                    "after-response" | "post-response" | "res" => {
                        req.scripts.post_response = code;
                    }
                    "tests" | "test" => {
                        req.scripts.tests = code;
                    }
                    _ => {}
                }
            }
        }

        if let Some(assertions) = get_seq(runtime, "assertions") {
            for a in assertions {
                let Some(expr) = get_str(a, "expression") else {
                    continue;
                };
                let op = get_str(a, "operator").unwrap_or("eq");
                let expected = value_to_string(get_val(a, "value"));
                let enabled = parse_enabled_flag(a);
                let expr_key = if enabled {
                    expr.to_string()
                } else {
                    format!("~{expr}")
                };
                let rhs = if expected.is_empty() {
                    op.to_string()
                } else {
                    format!("{op} {expected}")
                };
                if let Some(rule) = parse_assertion_kv(&expr_key, &rhs) {
                    req.scripts.assertions.push(rule);
                }
            }
        }
    }

    // Settings
    if let Some(settings) = get_val(val, "settings") {
        if let Some(timeout) = get_u64(settings, "timeout") {
            req.settings.timeout_ms = Some(timeout);
        }
        if let Some(follow) = get_bool(settings, "followRedirects") {
            req.settings.follow_redirects = Some(follow);
        }
        if let Some(max_redirs) = get_u64(settings, "maxRedirects") {
            req.settings.max_redirects = Some(max_redirs as usize);
        }
        if let Some(verify_ssl) = get_bool(settings, "verifySsl") {
            req.settings.verify_ssl = Some(verify_ssl);
        }
    }

    // Docs
    if let Some(docs) = get_str(val, "docs") {
        let cleaned = docs.trim().to_string();
        if !cleaned.is_empty() {
            req.description = Some(cleaned);
        }
    }

    Ok((req, seq))
}

fn parse_yaml_body(body_val: &Value, protocol: RequestProtocol) -> BodyType {
    // GraphQL shorthand: `{ query: ..., variables: ... }` directly under `body:`
    if protocol == RequestProtocol::Graphql
        && (get_str(body_val, "query").is_some() || get_val(body_val, "variables").is_some())
    {
        return BodyType::GraphQL {
            query: get_str(body_val, "query").unwrap_or("").to_string(),
            variables: value_to_string(get_val(body_val, "variables")),
        };
    }

    let btype = get_str(body_val, "type")
        .or_else(|| get_str(body_val, "mode"))
        .unwrap_or("none")
        .to_ascii_lowercase();

    let data = get_val(body_val, "data");

    match btype.as_str() {
        "none" => BodyType::None,
        "json" => BodyType::Json(data.map(yaml_data_to_string).unwrap_or_default()),
        "xml" => BodyType::Xml(data.map(yaml_data_to_string).unwrap_or_default()),
        "text" => BodyType::Text(data.map(yaml_data_to_string).unwrap_or_default()),
        "sparql" => BodyType::Raw {
            content: data.map(yaml_data_to_string).unwrap_or_default(),
            content_type: Some("application/sparql-query".to_string()),
        },
        "graphql" => {
            if let Some(d) = data {
                BodyType::GraphQL {
                    query: get_str(d, "query").unwrap_or("").to_string(),
                    variables: value_to_string(get_val(d, "variables")),
                }
            } else {
                BodyType::None
            }
        }
        "form-urlencoded" | "formurlencoded" => {
            let items = data
                .and_then(|d| d.as_sequence())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|item| {
                            let key = get_str(item, "name").or_else(|| get_str(item, "key"))?;
                            Some(ParamItem {
                                key: key.to_string(),
                                value: value_to_string(get_val(item, "value")),
                                enabled: parse_enabled_flag(item),
                                description: None,
                            })
                        })
                        .collect()
                })
                .unwrap_or_default();
            BodyType::FormUrlEncoded(items)
        }
        "multipart-form" | "multipartform" => {
            let parts = data
                .and_then(|d| d.as_sequence())
                .map(|arr| {
                    arr.iter()
                        .filter(|item| parse_enabled_flag(item))
                        .filter_map(|item| {
                            let name = get_str(item, "name")
                                .or_else(|| get_str(item, "key"))?
                                .to_string();
                            let ptype = get_str(item, "type").unwrap_or("text");
                            let content_type = get_str(item, "contentType").map(String::from);
                            if ptype.eq_ignore_ascii_case("file") {
                                let file_path = get_val(item, "value")
                                    .and_then(|v| {
                                        v.as_sequence()
                                            .and_then(|seq| seq.first())
                                            .and_then(|f| f.as_str())
                                            .or_else(|| v.as_str())
                                    })
                                    .unwrap_or("")
                                    .to_string();
                                Some(MultipartPart {
                                    name,
                                    value: None,
                                    file_path: Some(file_path),
                                    content_type,
                                })
                            } else {
                                Some(MultipartPart {
                                    name,
                                    value: Some(value_to_string(get_val(item, "value"))),
                                    file_path: None,
                                    content_type,
                                })
                            }
                        })
                        .collect()
                })
                .unwrap_or_default();
            BodyType::Multipart(parts)
        }
        "file" => {
            let mut file_path = String::new();
            let mut content_type = None;
            if let Some(d) = data {
                if let Some(s) = d.as_str() {
                    file_path = s.to_string();
                } else if let Some(arr) = d.as_sequence() {
                    let chosen = arr
                        .iter()
                        .find(|f| get_bool(f, "selected").unwrap_or(true))
                        .or_else(|| arr.first());
                    if let Some(entry) = chosen {
                        file_path = get_str(entry, "filePath")
                            .or_else(|| get_str(entry, "path"))
                            .unwrap_or("")
                            .to_string();
                        content_type = get_str(entry, "contentType").map(String::from);
                    }
                }
            }
            BodyType::Binary {
                file_path,
                content_type,
            }
        }
        _ => BodyType::None,
    }
}

fn parse_yaml_auth(auth_val: &Value) -> AuthConfig {
    if let Some(s) = auth_val.as_str() {
        return match s.trim().to_ascii_lowercase().as_str() {
            "none" => AuthConfig::None,
            _ => AuthConfig::Inherit,
        };
    }

    let mode = get_str(auth_val, "type")
        .or_else(|| get_str(auth_val, "mode"))
        .unwrap_or("inherit")
        .to_ascii_lowercase();

    match mode.as_str() {
        "none" => AuthConfig::None,
        "bearer" => {
            let inner = get_val(auth_val, "bearer").unwrap_or(auth_val);
            AuthConfig::Bearer {
                token: get_str(inner, "token").unwrap_or("").to_string(),
            }
        }
        "basic" => {
            let inner = get_val(auth_val, "basic").unwrap_or(auth_val);
            AuthConfig::Basic {
                username: get_str(inner, "username").unwrap_or("").to_string(),
                password: get_str(inner, "password").unwrap_or("").to_string(),
            }
        }
        "apikey" => {
            let inner = get_val(auth_val, "apikey").unwrap_or(auth_val);
            let placement = get_str(inner, "placement")
                .or_else(|| get_str(inner, "in"))
                .unwrap_or("header");
            AuthConfig::ApiKey {
                key: get_str(inner, "key").unwrap_or("").to_string(),
                value: get_str(inner, "value").unwrap_or("").to_string(),
                in_header: !placement.eq_ignore_ascii_case("query"),
            }
        }
        "awsv4" => {
            let inner = get_val(auth_val, "awsv4").unwrap_or(auth_val);
            let profile = get_str(inner, "profileName").unwrap_or("").to_string();
            AuthConfig::AwsSigV4 {
                use_profile: !profile.is_empty(),
                profile,
                credentials_path: None,
                access_key: get_str(inner, "accessKeyId").unwrap_or("").to_string(),
                secret_key: get_str(inner, "secretAccessKey").unwrap_or("").to_string(),
                region: get_str(inner, "region").unwrap_or("").to_string(),
                service: get_str(inner, "service").unwrap_or("").to_string(),
                session_token: get_str(inner, "sessionToken")
                    .filter(|s| !s.is_empty())
                    .map(String::from),
            }
        }
        "digest" => {
            let inner = get_val(auth_val, "digest").unwrap_or(auth_val);
            AuthConfig::Digest {
                username: get_str(inner, "username").unwrap_or("").to_string(),
                password: get_str(inner, "password").unwrap_or("").to_string(),
                realm: None,
                nonce: None,
                qop: None,
                algorithm: None,
            }
        }
        "ntlm" => {
            let inner = get_val(auth_val, "ntlm").unwrap_or(auth_val);
            AuthConfig::Ntlm {
                username: get_str(inner, "username").unwrap_or("").to_string(),
                password: get_str(inner, "password").unwrap_or("").to_string(),
                domain: get_str(inner, "domain").unwrap_or("").to_string(),
                workstation: String::new(),
            }
        }
        "wsse" => {
            let inner = get_val(auth_val, "wsse").unwrap_or(auth_val);
            AuthConfig::Wsse {
                username: get_str(inner, "username").unwrap_or("").to_string(),
                password: get_str(inner, "password").unwrap_or("").to_string(),
                digest_password: get_bool(inner, "digestPassword").unwrap_or(false),
            }
        }
        "oauth2" => {
            let inner = get_val(auth_val, "oauth2").unwrap_or(auth_val);
            AuthConfig::OAuth2 {
                grant_type: get_str(inner, "grantType")
                    .unwrap_or("client_credentials")
                    .to_string(),
                access_token: get_str(inner, "accessToken").unwrap_or("").to_string(),
                token_url: get_str(inner, "accessTokenUrl").map(String::from),
                client_id: get_str(inner, "clientId").map(String::from),
                client_secret: get_str(inner, "clientSecret").map(String::from),
                auth_url: get_str(inner, "authorizationUrl").map(String::from),
                redirect_uri: get_str(inner, "callbackUrl").map(String::from),
                scope: get_str(inner, "scope").map(String::from),
                username: get_str(inner, "username").map(String::from),
                password: get_str(inner, "password").map(String::from),
                refresh_token: get_str(inner, "refreshToken").map(String::from),
                expires_at: None,
                use_pkce: get_bool(inner, "pkce").unwrap_or(false),
                auto_refresh: false,
            }
        }
        _ => AuthConfig::Inherit,
    }
}

fn parse_http_method(s: &str) -> HttpMethod {
    match s.trim().to_ascii_uppercase().as_str() {
        "POST" => HttpMethod::POST,
        "PUT" => HttpMethod::PUT,
        "PATCH" => HttpMethod::PATCH,
        "DELETE" => HttpMethod::DELETE,
        "HEAD" => HttpMethod::HEAD,
        "OPTIONS" => HttpMethod::OPTIONS,
        _ => HttpMethod::GET,
    }
}

fn parse_enabled_flag(item: &Value) -> bool {
    if let Some(disabled) = get_bool(item, "disabled") {
        return !disabled;
    }
    get_bool(item, "enabled").unwrap_or(true)
}

fn has_key(map: &serde_yml::Mapping, key: &str) -> bool {
    map.contains_key(Value::String(key.to_string()))
}

fn get_val<'a>(val: &'a Value, key: &str) -> Option<&'a Value> {
    val.as_mapping()
        .and_then(|m| m.get(Value::String(key.to_string())))
}

fn get_str<'a>(val: &'a Value, key: &str) -> Option<&'a str> {
    get_val(val, key).and_then(|v| v.as_str())
}

fn get_bool(val: &Value, key: &str) -> Option<bool> {
    get_val(val, key).and_then(|v| v.as_bool())
}

fn get_u64(val: &Value, key: &str) -> Option<u64> {
    get_val(val, key).and_then(|v| v.as_u64())
}

fn get_seq<'a>(val: &'a Value, key: &str) -> Option<&'a Vec<Value>> {
    get_val(val, key).and_then(|v| v.as_sequence())
}

fn value_to_string(val: Option<&Value>) -> String {
    match val {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::Bool(b)) => b.to_string(),
        Some(Value::Null) | None => String::new(),
        Some(other) => serde_yml::to_string(other)
            .unwrap_or_default()
            .trim()
            .to_string(),
    }
}

fn yaml_data_to_string(val: &Value) -> String {
    match val {
        Value::String(s) => s.trim_end_matches('\n').to_string(),
        Value::Null => String::new(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        other => serde_json::to_string_pretty(other).unwrap_or_else(|_| value_to_string(Some(other))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::importers::bruno::import_bruno_directory;

    #[test]
    fn detects_bruno_yaml_vs_bru_and_json() {
        assert!(is_bruno_yaml("info:\n  name: Test\nhttp:\n  method: GET\n  url: https://example.com"));
        assert!(is_bruno_yaml("opencollection: 1.0.0\ninfo:\n  name: Col"));
        assert!(is_bruno_yaml("name: Dev\nvariables:\n  - name: base\n    value: https://dev.local"));
        assert!(!is_bruno_yaml("meta {\n  name: Test\n}\nget {\n  url: https://example.com\n}"));
        assert!(!is_bruno_yaml("{\"items\": []}"));
        assert!(!is_bruno_yaml("curl https://example.com"));
    }

    #[test]
    fn parses_http_request_yaml_with_runtime_and_settings() {
        let yml = r#"
info:
  name: Create User
  type: http
  seq: 2
http:
  method: POST
  url: "{{baseUrl}}/users/:userId"
  params:
    - name: verbose
      value: "true"
      type: query
      disabled: false
    - name: debug
      value: "1"
      type: query
      disabled: true
    - name: userId
      value: "42"
      type: path
  headers:
    - name: X-Request-Id
      value: abc-123
  body:
    type: json
    data: |
      {"name": "Ada"}
  auth:
    type: bearer
    token: "{{apiToken}}"
runtime:
  variables:
    - name: role
      value: admin
    - name: unused
      value: nope
      disabled: true
  scripts:
    - type: before-request
      code: |
        bru.setVar("ts", Date.now());
    - type: after-response
      code: |
        console.log(res.status);
    - type: tests
      code: |
        test("created", () => {});
  assertions:
    - expression: res.status
      operator: eq
      value: "201"
settings:
  timeout: 3000
  followRedirects: false
  maxRedirects: 2
  verifySsl: true
docs: |
  Creates a new user.
"#;

        let (req, seq) = parse_bruno_yaml_request_with_seq(yml, "fallback").unwrap();
        assert_eq!(seq, Some(2));
        assert_eq!(req.name, "Create User");
        assert_eq!(req.method, HttpMethod::POST);
        assert_eq!(req.url, "{{baseUrl}}/users/:userId");
        assert_eq!(req.protocol, RequestProtocol::Http);
        assert_eq!(req.params.len(), 2);
        assert!(req.params[0].enabled);
        assert!(!req.params[1].enabled);
        assert_eq!(req.variables.get("userId").map(String::as_str), Some("42"));
        assert_eq!(req.variables.get("role").map(String::as_str), Some("admin"));
        assert_eq!(
            req.disabled_variables.get("unused").map(String::as_str),
            Some("nope")
        );
        assert_eq!(req.headers.len(), 1);
        assert_eq!(req.headers[0].key, "X-Request-Id");
        match req.auth {
            AuthConfig::Bearer { token } => assert_eq!(token, "{{apiToken}}"),
            other => panic!("expected Bearer auth, got {other:?}"),
        }
        assert!(!req.settings.inherit_auth);
        assert_eq!(req.settings.timeout_ms, Some(3000));
        assert_eq!(req.settings.follow_redirects, Some(false));
        assert_eq!(req.settings.max_redirects, Some(2));
        assert_eq!(req.settings.verify_ssl, Some(true));
        match req.body {
            BodyType::Json(s) => assert!(s.contains("\"name\": \"Ada\"")),
            other => panic!("expected Json body, got {other:?}"),
        }
        assert!(req.scripts.pre_request.contains("bru.setVar"));
        assert!(req.scripts.post_response.contains("console.log"));
        assert!(req.scripts.tests.contains("test(\"created\""));
        assert_eq!(req.scripts.assertions.len(), 1);
        assert_eq!(req.description.as_deref(), Some("Creates a new user."));
    }

    #[test]
    fn parses_graphql_grpc_and_websocket_requests() {
        let gql = r#"
info:
  name: Get Viewer
  type: graphql
graphql:
  method: POST
  url: https://api.example.com/graphql
  body:
    query: "query { viewer { id } }"
    variables: "{}"
"#;
        let req = parse_bruno_yaml_request(gql, "gql").unwrap();
        assert_eq!(req.protocol, RequestProtocol::Graphql);
        assert_eq!(req.method, HttpMethod::POST);
        match req.body {
            BodyType::GraphQL { query, variables } => {
                assert!(query.contains("viewer"));
                assert_eq!(variables, "{}");
            }
            other => panic!("expected GraphQL body, got {other:?}"),
        }

        let grpc = r#"
info:
  name: Say Hello
  type: grpc
grpc:
  url: grpc://localhost:50051/greeter.Greeter/SayHello
  metadata:
    - name: x-trace
      value: "123"
"#;
        let grpc_req = parse_bruno_yaml_request(grpc, "grpc").unwrap();
        assert_eq!(grpc_req.protocol, RequestProtocol::Grpc);
        assert_eq!(grpc_req.headers.len(), 1);

        let ws = r#"
info:
  name: Live Feed
  type: websocket
websocket:
  url: wss://echo.websocket.events
"#;
        let ws_req = parse_bruno_yaml_request(ws, "ws").unwrap();
        assert_eq!(ws_req.protocol, RequestProtocol::Websocket);
        assert_eq!(ws_req.url, "wss://echo.websocket.events");
    }

    #[test]
    fn parses_environment_yaml_with_secret_and_disabled() {
        let env_yml = r#"
name: Staging
variables:
  - name: baseUrl
    value: https://staging.example.com
  - name: apiKey
    value: super-secret
    secret: true
  - name: oldFlag
    value: "false"
    disabled: true
"#;
        let env = parse_bruno_yaml_environment("fallback", env_yml).unwrap();
        assert_eq!(env.name, "Staging");
        assert_eq!(env.variables.len(), 3);
        assert_eq!(env.variables[0].key, "baseUrl");
        assert!(env.variables[0].enabled);
        assert!(!env.variables[0].is_secret);
        assert!(env.variables[1].is_secret);
        assert!(!env.variables[2].enabled);
    }

    #[test]
    fn imports_opencollection_directory_with_mixed_yml_and_bru() {
        let tmp = std::env::temp_dir().join(format!("aura_bruno_yml_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(tmp.join("Users")).unwrap();
        std::fs::create_dir_all(tmp.join("environments")).unwrap();

        std::fs::write(
            tmp.join("opencollection.yml"),
            r#"
opencollection: 1.0.0
info:
  name: OpenCollection Demo
request:
  auth:
    type: bearer
    token: "{{colToken}}"
  variables:
    - name: baseUrl
      value: https://api.demo.dev
"#,
        )
        .unwrap();

        std::fs::write(
            tmp.join("Users").join("folder.yml"),
            r#"
info:
  name: User Endpoints
  seq: 1
request:
  auth:
    type: basic
    username: admin
    password: secret
"#,
        )
        .unwrap();

        // Both list.yml and list.bru exist: .yml must win
        std::fs::write(
            tmp.join("Users").join("list.bru"),
            "meta {\n  name: Legacy List\n  seq: 1\n}\nget {\n  url: https://legacy.local\n}\n",
        )
        .unwrap();
        std::fs::write(
            tmp.join("Users").join("list.yml"),
            "info:\n  name: YAML List\n  seq: 1\nhttp:\n  method: GET\n  url: https://yaml.local\n",
        )
        .unwrap();

        // A .bru-only request in the same folder should still load
        std::fs::write(
            tmp.join("Users").join("legacy_only.bru"),
            "meta {\n  name: Legacy Only\n  seq: 2\n}\nget {\n  url: https://legacy-only.local\n}\n",
        )
        .unwrap();

        std::fs::write(
            tmp.join("environments").join("prod.yml"),
            "name: Production\nvariables:\n  - name: baseUrl\n    value: https://prod.demo.dev\n",
        )
        .unwrap();

        let res = import_bruno_directory(&tmp).unwrap();
        let _ = std::fs::remove_dir_all(&tmp);

        assert_eq!(res.collection.name, "OpenCollection Demo");
        assert!(matches!(res.collection.auth, AuthConfig::Bearer { .. }));
        assert_eq!(
            res.collection.variables.get("baseUrl").map(String::as_str),
            Some("https://api.demo.dev")
        );
        assert_eq!(res.collection.folders.len(), 1);
        let folder = &res.collection.folders[0];
        assert_eq!(folder.name, "User Endpoints");
        assert!(matches!(folder.auth, AuthConfig::Basic { .. }));
        assert_eq!(folder.requests.len(), 2);
        assert_eq!(folder.requests[0].name, "YAML List");
        assert_eq!(folder.requests[0].url, "https://yaml.local");
        assert_eq!(folder.requests[1].name, "Legacy Only");
        assert_eq!(res.environments.len(), 1);
        assert_eq!(res.environments[0].name, "Production");
    }
}
