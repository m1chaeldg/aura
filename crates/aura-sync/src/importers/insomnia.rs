//! Insomnia export importer (v4 JSON/YAML and v5 YAML).

use anyhow::{anyhow, Context, Result};
use aura_core::model::{
    AuraRequest, AuthConfig, BodyType, Collection, EnvironmentProfile, Folder, HeaderItem,
    HttpMethod, MultipartPart, ParamItem, RequestProtocol, VariableItem,
};
use serde_json::Value;
use std::collections::{HashMap, HashSet};

/// Result of importing an Insomnia export (collection + environments).
#[derive(Debug, Clone)]
pub struct InsomniaImportResult {
    pub collection: Collection,
    pub environments: Vec<EnvironmentProfile>,
}

/// Returns `true` if `raw` looks like an Insomnia v4 (JSON/YAML) or v5 (YAML) export.
pub fn is_insomnia_document(raw: &str) -> bool {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return false;
    }
    if let Ok(val) = parse_json_or_yaml(trimmed) {
        return is_insomnia_value(&val);
    }
    false
}

/// Import an Insomnia export (v4 JSON/YAML or v5 YAML) into a `Collection`.
pub fn import_insomnia(raw: &str) -> Result<Collection> {
    Ok(import_insomnia_with_envs(raw)?.collection)
}

/// Import an Insomnia export (v4 JSON/YAML or v5 YAML) into a `Collection` and `EnvironmentProfile`s.
pub fn import_insomnia_with_envs(raw: &str) -> Result<InsomniaImportResult> {
    let root = parse_json_or_yaml(raw.trim()).context("Invalid JSON or YAML for Insomnia export")?;

    if is_insomnia_v5(&root) {
        return parse_insomnia_v5(&root);
    }

    if root.get("resources").and_then(|v| v.as_array()).is_some() {
        return parse_insomnia_v4(&root);
    }

    Err(anyhow!(
        "Unrecognized Insomnia export format (expected v4 'resources' array or v5 'type: collection.insomnia.rest/5.*')"
    ))
}

fn parse_json_or_yaml(trimmed: &str) -> Result<Value> {
    if trimmed.starts_with('{') {
        serde_json::from_str::<Value>(trimmed).context("Invalid JSON")
    } else {
        serde_yml::from_str::<Value>(trimmed).context("Invalid YAML")
    }
}

fn is_insomnia_v5(root: &Value) -> bool {
    root.get("type")
        .and_then(|v| v.as_str())
        .map(|t| t.starts_with("collection.insomnia.rest/5."))
        .unwrap_or(false)
}

fn is_insomnia_value(root: &Value) -> bool {
    if is_insomnia_v5(root) {
        return true;
    }
    let has_resources = root.get("resources").and_then(|v| v.as_array()).is_some();
    let has_export_format = root
        .get("__export_format")
        .and_then(|v| v.as_i64())
        .is_some();
    let has_insomnia_source = root
        .get("__export_source")
        .and_then(|v| v.as_str())
        .map(|s| s.to_ascii_lowercase().contains("insomnia"))
        .unwrap_or(false);
    has_resources && (has_export_format || has_insomnia_source || has_insomnia_resource_types(root))
}

fn has_insomnia_resource_types(root: &Value) -> bool {
    let Some(arr) = root.get("resources").and_then(|v| v.as_array()) else {
        return false;
    };
    arr.iter().any(|r| {
        matches!(
            r.get("_type").and_then(|t| t.as_str()),
            Some("workspace" | "request" | "request_group" | "environment")
        )
    })
}

// ---------------------------------------------------------------------------
// Insomnia v4 (JSON / YAML)
// ---------------------------------------------------------------------------

fn parse_insomnia_v4(root: &Value) -> Result<InsomniaImportResult> {
    let resources = root["resources"]
        .as_array()
        .context("Missing 'resources' array in Insomnia export")?;

    let mut col_name = "Imported Insomnia Collection".to_string();
    let mut workspace_id: Option<String> = None;

    for r in resources {
        if r["_type"].as_str() == Some("workspace") {
            let scope = r["scope"].as_str().unwrap_or("collection");
            if workspace_id.is_none() || scope == "collection" {
                if let Some(n) = r["name"].as_str().filter(|s| !s.trim().is_empty()) {
                    col_name = n.to_string();
                }
                if let Some(id) = r["_id"].as_str() {
                    workspace_id = Some(id.to_string());
                }
                if scope == "collection" {
                    break;
                }
            }
        }
    }

    // Collect folders and requests keyed by parentId
    let mut folders_by_id: HashMap<String, &Value> = HashMap::new();
    let mut children_folders: HashMap<String, Vec<&Value>> = HashMap::new();
    let mut children_requests: HashMap<String, Vec<&Value>> = HashMap::new();
    let mut env_resources: Vec<&Value> = Vec::new();

    for r in resources {
        match r["_type"].as_str() {
            Some("request_group") => {
                if let Some(id) = r["_id"].as_str() {
                    folders_by_id.insert(id.to_string(), r);
                }
                let parent = r["parentId"].as_str().unwrap_or("").to_string();
                children_folders.entry(parent).or_default().push(r);
            }
            Some("request") | Some("graphql") => {
                let parent = r["parentId"].as_str().unwrap_or("").to_string();
                children_requests.entry(parent).or_default().push(r);
            }
            Some("environment") => {
                env_resources.push(r);
            }
            _ => {}
        }
    }

    // Sort helper by metaSortKey
    let sort_by_key = |items: &mut Vec<&Value>| {
        items.sort_by(|a, b| {
            let ka = a["metaSortKey"].as_f64().unwrap_or(0.0);
            let kb = b["metaSortKey"].as_f64().unwrap_or(0.0);
            ka.partial_cmp(&kb).unwrap_or(std::cmp::Ordering::Equal)
        });
    };

    for list in children_folders.values_mut() {
        sort_by_key(list);
    }
    for list in children_requests.values_mut() {
        sort_by_key(list);
    }

    // Build folder/request tree
    let mut visited_folders = HashSet::new();
    let mut visited_requests = HashSet::new();
    let mut root_requests = Vec::new();
    let mut root_folders = Vec::new();

    if let Some(ws_id) = &workspace_id {
        if let Some(reqs) = children_requests.get(ws_id) {
            for r in reqs {
                visited_requests.insert(*r as *const Value as usize);
                root_requests.push(parse_insomnia_request(r));
            }
        }
        if let Some(flds) = children_folders.get(ws_id) {
            for f in flds {
                if let Some(folder) = build_v4_folder(
                    f,
                    &children_folders,
                    &children_requests,
                    &mut visited_folders,
                    &mut visited_requests,
                ) {
                    root_folders.push(folder);
                }
            }
        }
    }

    // Include any orphan top-level folders or requests (whose parentId isn't workspace or another folder)
    for r in resources {
        match r["_type"].as_str() {
            Some("request_group") => {
                let id = r["_id"].as_str().unwrap_or("");
                let parent = r["parentId"].as_str().unwrap_or("");
                if !id.is_empty()
                    && !visited_folders.contains(id)
                    && !folders_by_id.contains_key(parent)
                {
                    if let Some(folder) = build_v4_folder(
                        r,
                        &children_folders,
                        &children_requests,
                        &mut visited_folders,
                        &mut visited_requests,
                    ) {
                        root_folders.push(folder);
                    }
                }
            }
            Some("request") | Some("graphql") => {
                let ptr = r as *const Value as usize;
                let parent = r["parentId"].as_str().unwrap_or("");
                if !visited_requests.contains(&ptr) && !folders_by_id.contains_key(parent) {
                    visited_requests.insert(ptr);
                    root_requests.push(parse_insomnia_request(r));
                }
            }
            _ => {}
        }
    }

    // Environments: Base Environment -> collection.variables; sub-environments -> EnvironmentProfiles
    let (collection_vars, environments) =
        parse_v4_environments(&env_resources, workspace_id.as_deref());

    Ok(InsomniaImportResult {
        collection: Collection {
            id: uuid::Uuid::new_v4().to_string(),
            name: col_name,
            auth: AuthConfig::Inherit,
            variables: collection_vars,
            requests: root_requests,
            folders: root_folders,
        },
        environments,
    })
}

fn build_v4_folder(
    folder_val: &Value,
    children_folders: &HashMap<String, Vec<&Value>>,
    children_requests: &HashMap<String, Vec<&Value>>,
    visited_folders: &mut HashSet<String>,
    visited_requests: &mut HashSet<usize>,
) -> Option<Folder> {
    let id = folder_val["_id"].as_str().unwrap_or("").to_string();
    if !id.is_empty() && !visited_folders.insert(id.clone()) {
        return None;
    }

    let name = folder_val["name"]
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("Untitled Folder")
        .to_string();

    let auth = folder_val
        .get("authentication")
        .map(parse_insomnia_auth)
        .unwrap_or(AuthConfig::Inherit);

    let mut requests = Vec::new();
    if let Some(reqs) = children_requests.get(&id) {
        for r in reqs {
            visited_requests.insert(*r as *const Value as usize);
            requests.push(parse_insomnia_request(r));
        }
    }

    let mut subfolders = Vec::new();
    if let Some(flds) = children_folders.get(&id) {
        for sub in flds {
            if let Some(sf) = build_v4_folder(
                sub,
                children_folders,
                children_requests,
                visited_folders,
                visited_requests,
            ) {
                subfolders.push(sf);
            }
        }
    }

    Some(Folder {
        id: if id.is_empty() {
            uuid::Uuid::new_v4().to_string()
        } else {
            id
        },
        name,
        auth,
        requests,
        subfolders,
    })
}

fn parse_v4_environments(
    env_resources: &[&Value],
    workspace_id: Option<&str>,
) -> (HashMap<String, String>, Vec<EnvironmentProfile>) {
    let base_env = env_resources
        .iter()
        .copied()
        .find(|e| {
            let parent = e["parentId"].as_str();
            workspace_id.is_some() && parent == workspace_id
        })
        .or_else(|| {
            env_resources.iter().copied().find(|e| {
                e["name"]
                    .as_str()
                    .map(|n| n.eq_ignore_ascii_case("Base Environment"))
                    .unwrap_or(false)
            })
        });

    let mut base_vars: HashMap<String, String> = HashMap::new();
    let mut base_id: Option<&str> = None;

    if let Some(base) = base_env {
        base_id = base["_id"].as_str();
        if let Some(data) = base["data"].as_object() {
            for (k, v) in data {
                base_vars.insert(k.clone(), json_scalar_to_string(v));
            }
        }
    }

    let mut profiles = Vec::new();
    for env in env_resources {
        if let Some(bid) = base_id {
            if env["_id"].as_str() == Some(bid) {
                continue;
            }
        }
        let name = env["name"]
            .as_str()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("Imported Environment")
            .to_string();

        let mut merged = base_vars.clone();
        if let Some(data) = env["data"].as_object() {
            for (k, v) in data {
                merged.insert(k.clone(), json_scalar_to_string(v));
            }
        }

        let is_secret = env["isPrivate"].as_bool().unwrap_or(false);
        let mut keys: Vec<String> = merged.keys().cloned().collect();
        keys.sort();
        let variables = keys
            .into_iter()
            .map(|k| {
                let val = merged.remove(&k).unwrap_or_default();
                VariableItem {
                    key: k,
                    value: val,
                    enabled: true,
                    is_secret,
                }
            })
            .collect();

        profiles.push(EnvironmentProfile {
            id: uuid::Uuid::new_v4().to_string(),
            name,
            variables,
        });
    }

    (base_vars, profiles)
}

// ---------------------------------------------------------------------------
// Insomnia v5 (YAML)
// ---------------------------------------------------------------------------

fn parse_insomnia_v5(root: &Value) -> Result<InsomniaImportResult> {
    let name = root["name"]
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("Imported Insomnia Collection")
        .to_string();

    let mut requests = Vec::new();
    let mut folders = Vec::new();

    if let Some(items) = root["collection"].as_array() {
        for item in items {
            process_v5_item(item, &mut requests, &mut folders);
        }
    }

    let (variables, environments) = parse_v5_environments(root.get("environments"));

    Ok(InsomniaImportResult {
        collection: Collection {
            id: uuid::Uuid::new_v4().to_string(),
            name,
            auth: AuthConfig::Inherit,
            variables,
            requests,
            folders,
        },
        environments,
    })
}

fn process_v5_item(item: &Value, requests: &mut Vec<AuraRequest>, folders: &mut Vec<Folder>) {
    if let Some(children) = item.get("children").and_then(|c| c.as_array()) {
        let name = item["name"]
            .as_str()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("Untitled Folder")
            .to_string();
        let auth = item
            .get("authentication")
            .map(parse_insomnia_auth)
            .unwrap_or(AuthConfig::Inherit);
        let mut folder = Folder {
            id: uuid::Uuid::new_v4().to_string(),
            name,
            auth,
            requests: Vec::new(),
            subfolders: Vec::new(),
        };
        for child in children {
            process_v5_item(child, &mut folder.requests, &mut folder.subfolders);
        }
        folders.push(folder);
    } else if item.get("url").is_some() || item.get("method").is_some() {
        requests.push(parse_insomnia_request(item));
    }
}

fn parse_v5_environments(
    envs_val: Option<&Value>,
) -> (HashMap<String, String>, Vec<EnvironmentProfile>) {
    let mut base_vars = HashMap::new();
    let mut profiles = Vec::new();

    let Some(envs) = envs_val else {
        return (base_vars, profiles);
    };

    if let Some(data) = envs.get("data").and_then(|d| d.as_object()) {
        for (k, v) in data {
            base_vars.insert(k.clone(), json_scalar_to_string(v));
        }
    }

    if let Some(subs) = envs.get("subEnvironments").and_then(|s| s.as_array()) {
        for sub in subs {
            let name = sub["name"]
                .as_str()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or("Imported Environment")
                .to_string();
            let mut merged = base_vars.clone();
            if let Some(data) = sub.get("data").and_then(|d| d.as_object()) {
                for (k, v) in data {
                    merged.insert(k.clone(), json_scalar_to_string(v));
                }
            }
            let is_secret = sub["isPrivate"].as_bool().unwrap_or(false);
            let mut keys: Vec<String> = merged.keys().cloned().collect();
            keys.sort();
            let variables = keys
                .into_iter()
                .map(|k| {
                    let val = merged.remove(&k).unwrap_or_default();
                    VariableItem {
                        key: k,
                        value: val,
                        enabled: true,
                        is_secret,
                    }
                })
                .collect();
            profiles.push(EnvironmentProfile {
                id: uuid::Uuid::new_v4().to_string(),
                name,
                variables,
            });
        }
    }

    (base_vars, profiles)
}

// ---------------------------------------------------------------------------
// Shared Request / Auth / Body Parsers (v4 + v5)
// ---------------------------------------------------------------------------

fn parse_insomnia_request(r: &Value) -> AuraRequest {
    let name = r["name"]
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("Untitled Request");
    let method_str = r["method"].as_str().unwrap_or("GET");
    let url_str = r["url"].as_str().unwrap_or("");

    let method = match method_str.to_uppercase().as_str() {
        "POST" => HttpMethod::POST,
        "PUT" => HttpMethod::PUT,
        "PATCH" => HttpMethod::PATCH,
        "DELETE" => HttpMethod::DELETE,
        "HEAD" => HttpMethod::HEAD,
        "OPTIONS" => HttpMethod::OPTIONS,
        _ => HttpMethod::GET,
    };

    let mut req = AuraRequest::new(name, method, url_str);

    // Description (v4: r["description"], v5: r["meta"]["description"])
    if let Some(desc) = r["description"]
        .as_str()
        .or_else(|| r["meta"]["description"].as_str())
        .filter(|s| !s.trim().is_empty())
    {
        req.description = Some(desc.to_string());
    }

    // Headers
    if let Some(headers_arr) = r["headers"].as_array() {
        for h in headers_arr {
            if let Some(k) = h["name"].as_str() {
                let v = h["value"].as_str().unwrap_or("");
                let disabled = h["disabled"].as_bool().unwrap_or(false);
                req.headers.push(HeaderItem {
                    key: k.to_string(),
                    value: v.to_string(),
                    enabled: !disabled,
                    description: h["description"].as_str().map(String::from),
                });
            }
        }
    }

    // Query parameters
    if let Some(params_arr) = r["parameters"].as_array() {
        for p in params_arr {
            if let Some(k) = p["name"].as_str() {
                let v = p["value"].as_str().unwrap_or("");
                let disabled = p["disabled"].as_bool().unwrap_or(false);
                req.params.push(ParamItem {
                    key: k.to_string(),
                    value: v.to_string(),
                    enabled: !disabled,
                    description: p["description"].as_str().map(String::from),
                });
            }
        }
    }

    // Path parameters
    if let Some(path_params) = r["pathParameters"].as_array() {
        for pp in path_params {
            if let Some(k) = pp["name"].as_str() {
                let v = pp["value"].as_str().unwrap_or("");
                req.variables.insert(k.to_string(), v.to_string());
            }
        }
    }

    // Authentication
    if let Some(auth_val) = r.get("authentication") {
        req.auth = parse_insomnia_auth(auth_val);
        req.settings.inherit_auth = matches!(req.auth, AuthConfig::Inherit);
    }

    // Body
    if let Some(body_obj) = r.get("body") {
        parse_insomnia_body(&mut req, body_obj);
    }

    // Scripts (v4: preRequestScript / afterResponseScript; v5: scripts.preRequest / scripts.afterResponse)
    if let Some(pre) = r["preRequestScript"]
        .as_str()
        .or_else(|| r["scripts"]["preRequest"].as_str())
        .filter(|s| !s.trim().is_empty())
    {
        req.scripts.pre_request = pre.to_string();
    }
    if let Some(post) = r["afterResponseScript"]
        .as_str()
        .or_else(|| r["scripts"]["afterResponse"].as_str())
        .filter(|s| !s.trim().is_empty())
    {
        req.scripts.tests = post.to_string();
    }

    req
}

fn parse_insomnia_body(req: &mut AuraRequest, body_obj: &Value) {
    let mime = body_obj["mimeType"]
        .as_str()
        .unwrap_or("")
        .to_ascii_lowercase();

    if mime.contains("graphql") {
        let raw_text = body_obj["text"].as_str().unwrap_or("");
        let (query, variables) = if let Ok(gql_json) = serde_json::from_str::<Value>(raw_text) {
            let q = gql_json["query"].as_str().unwrap_or("").to_string();
            let v = match &gql_json["variables"] {
                Value::String(s) => s.clone(),
                Value::Null => String::new(),
                other => serde_json::to_string_pretty(other).unwrap_or_default(),
            };
            (q, v)
        } else {
            (raw_text.to_string(), String::new())
        };
        req.protocol = RequestProtocol::Graphql;
        req.body = BodyType::GraphQL { query, variables };
        return;
    }

    if mime.contains("x-www-form-urlencoded") {
        let mut items = Vec::new();
        if let Some(arr) = body_obj["params"].as_array() {
            for p in arr {
                if let Some(k) = p["name"].as_str() {
                    items.push(ParamItem {
                        key: k.to_string(),
                        value: p["value"].as_str().unwrap_or("").to_string(),
                        enabled: !p["disabled"].as_bool().unwrap_or(false),
                        description: p["description"].as_str().map(String::from),
                    });
                }
            }
        }
        req.body = BodyType::FormUrlEncoded(items);
        return;
    }

    if mime.contains("multipart/form-data") {
        let mut parts = Vec::new();
        if let Some(arr) = body_obj["params"].as_array() {
            for p in arr {
                if p["disabled"].as_bool().unwrap_or(false) {
                    continue;
                }
                if let Some(k) = p["name"].as_str() {
                    let is_file = p["type"].as_str() == Some("file")
                        || p["fileName"].as_str().map(|s| !s.is_empty()).unwrap_or(false);
                    let content_type = p["mimeType"].as_str().map(String::from);
                    if is_file {
                        parts.push(MultipartPart {
                            name: k.to_string(),
                            value: None,
                            file_path: Some(p["fileName"].as_str().unwrap_or("").to_string()),
                            content_type,
                        });
                    } else {
                        parts.push(MultipartPart {
                            name: k.to_string(),
                            value: Some(p["value"].as_str().unwrap_or("").to_string()),
                            file_path: None,
                            content_type,
                        });
                    }
                }
            }
        }
        req.body = BodyType::Multipart(parts);
        return;
    }

    if let Some(file_path) = body_obj["fileName"].as_str().filter(|s| !s.is_empty()) {
        req.body = BodyType::Binary {
            file_path: file_path.to_string(),
            content_type: if mime.is_empty() {
                None
            } else {
                Some(mime)
            },
        };
        return;
    }

    if let Some(text) = body_obj["text"].as_str() {
        if mime.contains("xml") {
            req.body = BodyType::Xml(text.to_string());
        } else if mime == "text/plain" {
            req.body = BodyType::Text(text.to_string());
        } else if mime.contains("json") {
            req.body = BodyType::Json(text.to_string());
        } else if !mime.is_empty() {
            req.body = BodyType::Raw {
                content: text.to_string(),
                content_type: Some(mime),
            };
        } else {
            let trimmed = text.trim_start();
            if trimmed.starts_with('<') {
                req.body = BodyType::Xml(text.to_string());
            } else if trimmed.starts_with('{') || trimmed.starts_with('[') {
                req.body = BodyType::Json(text.to_string());
            } else {
                req.body = BodyType::Text(text.to_string());
            }
        }
    }
}

fn parse_insomnia_auth(auth_val: &Value) -> AuthConfig {
    if auth_val["disabled"].as_bool().unwrap_or(false) {
        return AuthConfig::None;
    }
    let auth_type = auth_val["type"].as_str().unwrap_or("");
    match auth_type {
        "" => AuthConfig::Inherit,
        "none" => AuthConfig::None,
        "bearer" => AuthConfig::Bearer {
            token: auth_val["token"].as_str().unwrap_or("").to_string(),
        },
        "basic" => AuthConfig::Basic {
            username: auth_val["username"].as_str().unwrap_or("").to_string(),
            password: auth_val["password"].as_str().unwrap_or("").to_string(),
        },
        "apikey" => {
            let add_to = auth_val["addTo"].as_str().unwrap_or("header");
            AuthConfig::ApiKey {
                key: auth_val["key"].as_str().unwrap_or("").to_string(),
                value: auth_val["value"].as_str().unwrap_or("").to_string(),
                in_header: !add_to.eq_ignore_ascii_case("queryParams"),
            }
        }
        "iam" | "awsv4" => AuthConfig::AwsSigV4 {
            use_profile: false,
            profile: String::new(),
            credentials_path: None,
            access_key: auth_val["accessKeyId"].as_str().unwrap_or("").to_string(),
            secret_key: auth_val["secretAccessKey"].as_str().unwrap_or("").to_string(),
            region: auth_val["region"].as_str().unwrap_or("").to_string(),
            service: auth_val["service"].as_str().unwrap_or("").to_string(),
            session_token: opt_non_empty(auth_val["sessionToken"].as_str()),
        },
        "digest" => AuthConfig::Digest {
            username: auth_val["username"].as_str().unwrap_or("").to_string(),
            password: auth_val["password"].as_str().unwrap_or("").to_string(),
            realm: None,
            nonce: None,
            qop: None,
            algorithm: None,
        },
        "ntlm" => AuthConfig::Ntlm {
            username: auth_val["username"].as_str().unwrap_or("").to_string(),
            password: auth_val["password"].as_str().unwrap_or("").to_string(),
            domain: auth_val["domain"].as_str().unwrap_or("").to_string(),
            workstation: auth_val["workstation"].as_str().unwrap_or("").to_string(),
        },
        "oauth1" => AuthConfig::OAuth1 {
            consumer_key: auth_val["consumerKey"].as_str().unwrap_or("").to_string(),
            consumer_secret: auth_val["consumerSecret"].as_str().unwrap_or("").to_string(),
            token: auth_val["tokenKey"].as_str().unwrap_or("").to_string(),
            token_secret: auth_val["tokenSecret"].as_str().unwrap_or("").to_string(),
            signature_method: auth_val["signatureMethod"]
                .as_str()
                .unwrap_or("HMAC-SHA1")
                .to_string(),
            callback_url: opt_non_empty(auth_val["callback"].as_str()),
            realm: opt_non_empty(auth_val["realm"].as_str()),
            add_to_query: false,
        },
        "oauth2" => {
            let grant_type = auth_val["grantType"]
                .as_str()
                .filter(|s| !s.is_empty())
                .unwrap_or("client_credentials")
                .to_string();
            AuthConfig::OAuth2 {
                grant_type,
                access_token: auth_val["accessToken"].as_str().unwrap_or("").to_string(),
                token_url: opt_non_empty(auth_val["accessTokenUrl"].as_str()),
                client_id: opt_non_empty(auth_val["clientId"].as_str()),
                client_secret: opt_non_empty(auth_val["clientSecret"].as_str()),
                auth_url: opt_non_empty(auth_val["authorizationUrl"].as_str()),
                redirect_uri: opt_non_empty(auth_val["redirectUrl"].as_str()),
                scope: opt_non_empty(auth_val["scope"].as_str()),
                username: opt_non_empty(auth_val["username"].as_str()),
                password: opt_non_empty(auth_val["password"].as_str()),
                refresh_token: opt_non_empty(auth_val["refreshToken"].as_str()),
                expires_at: None,
                use_pkce: auth_val["usePkce"].as_bool().unwrap_or(false),
                auto_refresh: false,
            }
        }
        _ => AuthConfig::Inherit,
    }
}

fn opt_non_empty(s: Option<&str>) -> Option<String> {
    s.filter(|v| !v.is_empty()).map(String::from)
}

fn json_scalar_to_string(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}
