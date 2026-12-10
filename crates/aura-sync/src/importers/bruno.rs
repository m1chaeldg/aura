//! Bruno collection importer supporting both directory-based `.bru` collections
//! (`bruno.json`, `collection.bru`, `folder.bru`, `*.bru`, `environments/*.bru`),
//! OpenCollection YAML collections (`opencollection.yml`, `collection.yml`,
//! `folder.yml`, `*.yml`/`*.yaml`, `environments/*.yml`),
//! and single-file Bruno JSON exports.

use super::bruno_yaml::{
    parse_bruno_yaml_environment, parse_bruno_yaml_request_with_seq, parse_collection_yaml,
    parse_folder_yaml,
};
use anyhow::{anyhow, Context, Result};
use aura_core::assertions::parse_assertion_kv;
use aura_core::model::{
    AuraRequest, AuthConfig, BodyType, Collection, EnvironmentProfile, Folder, HeaderItem,
    HttpMethod, MultipartPart, ParamItem, RequestProtocol, VariableItem,
};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::path::Path;

/// Result of importing a Bruno collection (collection + any bundled environments).
#[derive(Debug, Clone)]
pub struct BrunoImportResult {
    pub collection: Collection,
    pub environments: Vec<EnvironmentProfile>,
}

/// Import a Bruno collection from a directory containing `bruno.json` (or `.bru` files).
pub fn import_bruno_directory(dir: &Path) -> Result<BrunoImportResult> {
    if !dir.exists() || !dir.is_dir() {
        return Err(anyhow!(
            "Bruno collection path '{}' is not a directory",
            dir.display()
        ));
    }

    let bruno_json_path = dir.join("bruno.json");
    let mut collection_name = dir
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "Imported Bruno Collection".to_string());

    let mut ignored: HashSet<String> = ["node_modules", ".git", "environments"]
        .into_iter()
        .map(String::from)
        .collect();

    if bruno_json_path.exists() {
        let raw = std::fs::read_to_string(&bruno_json_path)
            .with_context(|| format!("Failed to read {}", bruno_json_path.display()))?;
        let meta: Value = serde_json::from_str(&raw)
            .with_context(|| format!("Invalid JSON in {}", bruno_json_path.display()))?;
        if let Some(name) = meta.get("name").and_then(|v| v.as_str()) {
            if !name.trim().is_empty() {
                collection_name = name.trim().to_string();
            }
        }
        if let Some(arr) = meta.get("ignore").and_then(|v| v.as_array()) {
            for entry in arr {
                if let Some(s) = entry.as_str() {
                    ignored.insert(s.to_string());
                }
            }
        }
    }

    let mut collection = Collection {
        id: uuid::Uuid::new_v4().to_string(),
        name: collection_name.clone(),
        auth: AuthConfig::Inherit,
        variables: HashMap::new(),
        requests: Vec::new(),
        folders: Vec::new(),
    };

    // Parse optional collection.bru
    let collection_bru_path = dir.join("collection.bru");
    if collection_bru_path.exists() {
        if let Ok(content) = std::fs::read_to_string(&collection_bru_path) {
            let blocks = parse_bru_blocks(&content);
            collection.auth = parse_bru_auth(&blocks);
            for (k, v, enabled) in parse_bru_kv_block_named(&blocks, "vars:pre-request") {
                if enabled {
                    collection.variables.insert(k, v);
                }
            }
        }
    }

    // Parse optional opencollection.yml / collection.yml (takes precedence over bruno.json/collection.bru)
    for meta_file in [
        "collection.yaml",
        "collection.yml",
        "opencollection.yaml",
        "opencollection.yml",
    ] {
        let meta_path = dir.join(meta_file);
        if meta_path.exists() {
            if let Ok(content) = std::fs::read_to_string(&meta_path) {
                if let Ok(meta) = parse_collection_yaml(&content, &collection.name) {
                    if !meta.name.is_empty() {
                        collection.name = meta.name;
                    }
                    if !matches!(meta.auth, AuthConfig::Inherit) {
                        collection.auth = meta.auth;
                    }
                    collection.variables.extend(meta.variables);
                    ignored.extend(meta.ignored);
                }
            }
        }
    }

    // Parse requests and folders recursively
    let (requests, folders) = read_bruno_folder_contents(dir, &ignored)?;
    collection.requests = requests;
    collection.folders = folders;

    // Parse environments/*.yml / *.yaml / *.bru (preferring YAML if both exist for same stem)
    let mut environments = Vec::new();
    let env_dir = dir.join("environments");
    if env_dir.is_dir() {
        if let Ok(entries) = std::fs::read_dir(&env_dir) {
            let mut by_stem: HashMap<String, (u8, std::path::PathBuf)> = HashMap::new();
            for entry in entries.flatten() {
                let p = entry.path();
                let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("");
                let prio = match ext.to_ascii_lowercase().as_str() {
                    "yml" | "yaml" => 2,
                    "bru" => 1,
                    _ => continue,
                };
                let stem = p
                    .file_stem()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_default();
                if by_stem.get(&stem).is_none_or(|(existing, _)| prio > *existing) {
                    by_stem.insert(stem, (prio, p));
                }
            }
            let mut env_entries: Vec<(String, std::path::PathBuf)> = by_stem
                .into_iter()
                .map(|(stem, (_, p))| (stem, p))
                .collect();
            env_entries.sort_by(|a, b| a.0.cmp(&b.0));
            for (env_name, env_path) in env_entries {
                if let Ok(content) = std::fs::read_to_string(&env_path) {
                    let ext = env_path
                        .extension()
                        .and_then(|e| e.to_str())
                        .unwrap_or("")
                        .to_ascii_lowercase();
                    if ext == "yml" || ext == "yaml" {
                        if let Ok(env) = parse_bruno_yaml_environment(&env_name, &content) {
                            environments.push(env);
                        }
                    } else {
                        environments.push(parse_bru_environment(&env_name, &content));
                    }
                }
            }
        }
    }

    Ok(BrunoImportResult {
        collection,
        environments,
    })
}

fn read_bruno_folder_contents(
    dir: &Path,
    ignored: &HashSet<String>,
) -> Result<(Vec<AuraRequest>, Vec<Folder>)> {
    let mut req_candidates: HashMap<String, (u8, std::path::PathBuf)> = HashMap::new();
    let mut folder_entries: Vec<(usize, String, Folder)> = Vec::new();

    let entries = std::fs::read_dir(dir)
        .with_context(|| format!("Failed to read directory {}", dir.display()))?;

    for entry in entries.flatten() {
        let path = entry.path();
        let file_name = entry.file_name().to_string_lossy().to_string();
        if ignored.contains(&file_name) || file_name.starts_with('.') {
            continue;
        }

        if path.is_dir() {
            let mut folder_name = file_name.clone();
            let mut folder_seq = usize::MAX;
            let mut folder_auth = AuthConfig::Inherit;

            let folder_bru = path.join("folder.bru");
            if folder_bru.exists() {
                if let Ok(content) = std::fs::read_to_string(&folder_bru) {
                    let blocks = parse_bru_blocks(&content);
                    if let Some((meta_name, seq, _)) = parse_bru_meta(&blocks) {
                        if !meta_name.is_empty() {
                            folder_name = meta_name;
                        }
                        if let Some(s) = seq {
                            folder_seq = s;
                        }
                    }
                    folder_auth = parse_bru_auth(&blocks);
                }
            }

            // folder.yml / folder.yaml takes precedence over folder.bru
            for folder_yml_name in ["folder.yaml", "folder.yml"] {
                let folder_yml = path.join(folder_yml_name);
                if folder_yml.exists() {
                    if let Ok(content) = std::fs::read_to_string(&folder_yml) {
                        if let Ok(meta) = parse_folder_yaml(&content) {
                            if let Some(n) = meta.name {
                                folder_name = n;
                            }
                            if let Some(s) = meta.seq {
                                folder_seq = s;
                            }
                            if !matches!(meta.auth, AuthConfig::Inherit) {
                                folder_auth = meta.auth;
                            }
                        }
                    }
                }
            }

            let (sub_reqs, sub_folders) = read_bruno_folder_contents(&path, ignored)?;
            let folder = Folder {
                id: uuid::Uuid::new_v4().to_string(),
                name: folder_name.clone(),
                auth: folder_auth,
                requests: sub_reqs,
                subfolders: sub_folders,
            };
            folder_entries.push((folder_seq, folder_name, folder));
        } else {
            let lower_name = file_name.to_ascii_lowercase();
            let is_meta_file = matches!(
                lower_name.as_str(),
                "collection.bru"
                    | "folder.bru"
                    | "opencollection.yml"
                    | "opencollection.yaml"
                    | "collection.yml"
                    | "collection.yaml"
                    | "folder.yml"
                    | "folder.yaml"
            );
            if is_meta_file {
                continue;
            }
            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            let prio = match ext.as_str() {
                "yml" | "yaml" => 2,
                "bru" => 1,
                _ => continue,
            };
            let stem = path
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default();
            if req_candidates
                .get(&stem)
                .is_none_or(|(existing, _)| prio > *existing)
            {
                req_candidates.insert(stem, (prio, path));
            }
        }
    }

    let mut req_entries: Vec<(usize, String, AuraRequest)> = Vec::new();
    for (_, (prio, path)) in req_candidates {
        let content = std::fs::read_to_string(&path)
            .with_context(|| format!("Failed to read {}", path.display()))?;
        let fallback_name = path
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "Untitled".to_string());
        let (req, seq) = if prio == 2 {
            parse_bruno_yaml_request_with_seq(&content, &fallback_name)?
        } else {
            parse_bru_request_with_seq(&content, &fallback_name)?
        };
        let name_key = req.name.clone();
        req_entries.push((seq.unwrap_or(usize::MAX), name_key, req));
    }

    req_entries.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    folder_entries.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));

    Ok((
        req_entries.into_iter().map(|(_, _, r)| r).collect(),
        folder_entries.into_iter().map(|(_, _, f)| f).collect(),
    ))
}

/// Import a single `.bru` request file content into an `AuraRequest`.
pub fn parse_bru_request(content: &str, fallback_name: &str) -> Result<AuraRequest> {
    let (req, _) = parse_bru_request_with_seq(content, fallback_name)?;
    Ok(req)
}

fn parse_bru_request_with_seq(
    content: &str,
    fallback_name: &str,
) -> Result<(AuraRequest, Option<usize>)> {
    let blocks = parse_bru_blocks(content);
    let (meta_name, seq, meta_type) = parse_bru_meta(&blocks).unwrap_or_default();
    let name = if meta_name.is_empty() {
        fallback_name.to_string()
    } else {
        meta_name
    };

    // Find HTTP method block: get, post, put, delete, patch, head, options
    let mut method = HttpMethod::GET;
    let mut url = String::new();
    let mut body_mode_hint = String::new();
    let mut auth_mode_hint = String::new();

    for m_name in ["get", "post", "put", "delete", "patch", "head", "options"] {
        if let Some(block_body) = find_block(&blocks, m_name) {
            method = match m_name {
                "post" => HttpMethod::POST,
                "put" => HttpMethod::PUT,
                "delete" => HttpMethod::DELETE,
                "patch" => HttpMethod::PATCH,
                "head" => HttpMethod::HEAD,
                "options" => HttpMethod::OPTIONS,
                _ => HttpMethod::GET,
            };
            for (k, v, _) in parse_kv_lines(block_body) {
                match k.as_str() {
                    "url" => url = v,
                    "body" => body_mode_hint = v.to_lowercase(),
                    "auth" => auth_mode_hint = v.to_lowercase(),
                    _ => {}
                }
            }
            break;
        }
    }

    let mut req = AuraRequest::new(name, method, url);
    if meta_type.eq_ignore_ascii_case("graphql") {
        req.protocol = RequestProtocol::Graphql;
    }

    // Query params
    for (k, v, enabled) in parse_bru_kv_block_named(&blocks, "params:query") {
        req.params.push(ParamItem {
            key: k,
            value: v,
            enabled,
            description: None,
        });
    }

    // Path params -> store as request variables if not already set
    for (k, v, enabled) in parse_bru_kv_block_named(&blocks, "params:path") {
        if enabled {
            req.variables.insert(k, v);
        } else {
            req.disabled_variables.insert(k, v);
        }
    }

    // Headers
    for (k, v, enabled) in parse_bru_kv_block_named(&blocks, "headers") {
        req.headers.push(HeaderItem {
            key: k,
            value: v,
            enabled,
            description: None,
        });
    }

    // Auth
    req.auth = parse_bru_auth_with_hint(&blocks, &auth_mode_hint);
    if !matches!(req.auth, AuthConfig::Inherit) {
        req.settings.inherit_auth = false;
    }

    // Body
    req.body = parse_bru_body(&blocks, &body_mode_hint);

    // Request-level vars
    for (k, v, enabled) in parse_bru_kv_block_named(&blocks, "vars:pre-request") {
        if enabled {
            req.variables.insert(k, v);
        } else {
            req.disabled_variables.insert(k, v);
        }
    }

    // Scripts
    if let Some(pre) = find_block(&blocks, "script:pre-request") {
        req.scripts.pre_request = dedent_block(pre);
    }
    if let Some(post) = find_block(&blocks, "script:post-response") {
        req.scripts.post_response = dedent_block(post);
    }
    if let Some(tests) = find_block(&blocks, "tests") {
        req.scripts.tests = dedent_block(tests);
    }

    // Assertions
    if let Some(assert_body) = find_block(&blocks, "assert") {
        for (expr, rhs, enabled) in parse_kv_lines(assert_body) {
            let expr_key = if enabled { expr } else { format!("~{expr}") };
            if let Some(rule) = parse_assertion_kv(&expr_key, &rhs) {
                req.scripts.assertions.push(rule);
            }
        }
    }

    // Docs
    if let Some(docs) = find_block(&blocks, "docs") {
        let cleaned = dedent_block(docs);
        if !cleaned.is_empty() {
            req.description = Some(cleaned);
        }
    }

    Ok((req, seq))
}

/// Parse a Bruno `environments/*.bru` file into an `EnvironmentProfile`.
pub fn parse_bru_environment(name: &str, content: &str) -> EnvironmentProfile {
    let blocks = parse_bru_blocks(content);
    let mut secret_keys: HashSet<String> = HashSet::new();

    if let Some(secret_block) = find_array_block(&blocks, "vars:secret") {
        for line in secret_block.lines() {
            let trimmed = line.trim().trim_end_matches(',');
            if !trimmed.is_empty() && !trimmed.starts_with("//") && !trimmed.starts_with('#') {
                secret_keys.insert(unquote_bru_value(trimmed));
            }
        }
    }

    let mut variables = Vec::new();
    for (k, v, enabled) in parse_bru_kv_block_named(&blocks, "vars") {
        let is_secret = secret_keys.contains(&k);
        variables.push(VariableItem {
            key: k,
            value: v,
            enabled,
            is_secret,
        });
    }

    // Include any secret keys that were declared in vars:secret even if not in vars {}
    for sk in secret_keys {
        if !variables.iter().any(|v| v.key == sk) {
            variables.push(VariableItem {
                key: sk,
                value: String::new(),
                enabled: true,
                is_secret: true,
            });
        }
    }

    EnvironmentProfile {
        id: uuid::Uuid::new_v4().to_string(),
        name: name.to_string(),
        variables,
    }
}

/// Import a single-file Bruno JSON export (`Export Collection -> Bruno Collection`).
pub fn import_bruno_json(json_str: &str) -> Result<BrunoImportResult> {
    let root: Value =
        serde_json::from_str(json_str).context("Invalid JSON for Bruno Collection")?;

    let name = root["name"]
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("Imported Bruno Collection")
        .to_string();

    let mut collection = Collection {
        id: uuid::Uuid::new_v4().to_string(),
        name,
        auth: AuthConfig::Inherit,
        variables: HashMap::new(),
        requests: Vec::new(),
        folders: Vec::new(),
    };

    if let Some(root_req) = root.get("root").and_then(|r| r.get("request")) {
        if let Some(auth_val) = root_req.get("auth") {
            collection.auth = parse_bruno_json_auth(auth_val);
        }
        if let Some(vars) = root_req
            .get("vars")
            .and_then(|v| v.get("req"))
            .and_then(|v| v.as_array())
        {
            for var in vars {
                if var["enabled"].as_bool().unwrap_or(true) {
                    if let (Some(k), Some(v)) = (var["name"].as_str(), var["value"].as_str()) {
                        collection.variables.insert(k.to_string(), v.to_string());
                    }
                }
            }
        }
    }

    if let Some(items) = root["items"].as_array() {
        process_bruno_json_items(items, &mut collection.requests, &mut collection.folders);
    }

    let mut environments = Vec::new();
    if let Some(envs) = root["environments"].as_array() {
        for env in envs {
            let env_name = env["name"].as_str().unwrap_or("Environment").to_string();
            let mut vars = Vec::new();
            if let Some(var_arr) = env["variables"].as_array() {
                for v in var_arr {
                    if let Some(k) = v["name"].as_str() {
                        vars.push(VariableItem {
                            key: k.to_string(),
                            value: v["value"].as_str().unwrap_or("").to_string(),
                            enabled: v["enabled"].as_bool().unwrap_or(true),
                            is_secret: v["secret"].as_bool().unwrap_or(false),
                        });
                    }
                }
            }
            environments.push(EnvironmentProfile {
                id: uuid::Uuid::new_v4().to_string(),
                name: env_name,
                variables: vars,
            });
        }
    }

    Ok(BrunoImportResult {
        collection,
        environments,
    })
}

fn process_bruno_json_items(
    items: &[Value],
    requests: &mut Vec<AuraRequest>,
    folders: &mut Vec<Folder>,
) {
    let mut sorted_items: Vec<&Value> = items.iter().collect();
    sorted_items.sort_by_key(|v| v["seq"].as_u64().unwrap_or(u64::MAX));

    for item in sorted_items {
        let item_type = item["type"].as_str().unwrap_or("");
        let name = item["name"].as_str().unwrap_or("Untitled").to_string();
        if item_type == "folder" || item.get("items").and_then(|v| v.as_array()).is_some() {
            let mut folder = Folder {
                id: uuid::Uuid::new_v4().to_string(),
                name,
                auth: item
                    .get("root")
                    .and_then(|r| r.get("request"))
                    .and_then(|r| r.get("auth"))
                    .map(parse_bruno_json_auth)
                    .unwrap_or(AuthConfig::Inherit),
                requests: Vec::new(),
                subfolders: Vec::new(),
            };
            if let Some(sub_items) = item["items"].as_array() {
                process_bruno_json_items(sub_items, &mut folder.requests, &mut folder.subfolders);
            }
            folders.push(folder);
        } else if let Some(req_val) = item.get("request") {
            if let Some(req) = parse_bruno_json_request(&name, item_type, req_val) {
                requests.push(req);
            }
        }
    }
}

fn parse_bruno_json_request(name: &str, item_type: &str, req_val: &Value) -> Option<AuraRequest> {
    let method_str = req_val["method"].as_str().unwrap_or("GET");
    let method = match method_str.to_uppercase().as_str() {
        "POST" => HttpMethod::POST,
        "PUT" => HttpMethod::PUT,
        "PATCH" => HttpMethod::PATCH,
        "DELETE" => HttpMethod::DELETE,
        "HEAD" => HttpMethod::HEAD,
        "OPTIONS" => HttpMethod::OPTIONS,
        _ => HttpMethod::GET,
    };
    let url = req_val["url"].as_str().unwrap_or("").to_string();
    let mut req = AuraRequest::new(name, method, url);
    if item_type == "graphql-request" {
        req.protocol = RequestProtocol::Graphql;
    }

    if let Some(params) = req_val["params"].as_array() {
        for p in params {
            if let (Some(k), Some(v)) = (p["name"].as_str(), p["value"].as_str()) {
                let ptype = p["type"].as_str().unwrap_or("query");
                let enabled = p["enabled"].as_bool().unwrap_or(true);
                if ptype == "path" {
                    if enabled {
                        req.variables.insert(k.to_string(), v.to_string());
                    } else {
                        req.disabled_variables.insert(k.to_string(), v.to_string());
                    }
                } else {
                    req.params.push(ParamItem {
                        key: k.to_string(),
                        value: v.to_string(),
                        enabled,
                        description: None,
                    });
                }
            }
        }
    }

    if let Some(headers) = req_val["headers"].as_array() {
        for h in headers {
            if let (Some(k), Some(v)) = (h["name"].as_str(), h["value"].as_str()) {
                req.headers.push(HeaderItem {
                    key: k.to_string(),
                    value: v.to_string(),
                    enabled: h["enabled"].as_bool().unwrap_or(true),
                    description: None,
                });
            }
        }
    }

    if let Some(auth_val) = req_val.get("auth") {
        req.auth = parse_bruno_json_auth(auth_val);
        req.settings.inherit_auth = matches!(req.auth, AuthConfig::Inherit);
    }

    if let Some(body_val) = req_val.get("body") {
        let mode = body_val["mode"].as_str().unwrap_or("none");
        req.body = match mode {
            "json" => BodyType::Json(body_val["json"].as_str().unwrap_or("").to_string()),
            "xml" => BodyType::Xml(body_val["xml"].as_str().unwrap_or("").to_string()),
            "text" => BodyType::Text(body_val["text"].as_str().unwrap_or("").to_string()),
            "sparql" => BodyType::Raw {
                content: body_val["sparql"].as_str().unwrap_or("").to_string(),
                content_type: Some("application/sparql-query".to_string()),
            },
            "formUrlEncoded" => {
                let items = body_val["formUrlEncoded"]
                    .as_array()
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|item| {
                                Some(ParamItem {
                                    key: item["name"].as_str()?.to_string(),
                                    value: item["value"].as_str().unwrap_or("").to_string(),
                                    enabled: item["enabled"].as_bool().unwrap_or(true),
                                    description: None,
                                })
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                BodyType::FormUrlEncoded(items)
            }
            "multipartForm" => {
                let parts = body_val["multipartForm"]
                    .as_array()
                    .map(|arr| {
                        arr.iter()
                            .filter(|item| item["enabled"].as_bool().unwrap_or(true))
                            .filter_map(|item| {
                                let name = item["name"].as_str()?.to_string();
                                let ptype = item["type"].as_str().unwrap_or("text");
                                if ptype == "file" {
                                    let file_path = item["value"]
                                        .as_array()
                                        .and_then(|a| a.first())
                                        .and_then(|v| v.as_str())
                                        .or_else(|| item["value"].as_str())
                                        .unwrap_or("")
                                        .to_string();
                                    Some(MultipartPart {
                                        name,
                                        value: None,
                                        file_path: Some(file_path),
                                        content_type: item["contentType"]
                                            .as_str()
                                            .map(String::from),
                                    })
                                } else {
                                    Some(MultipartPart {
                                        name,
                                        value: Some(
                                            item["value"].as_str().unwrap_or("").to_string(),
                                        ),
                                        file_path: None,
                                        content_type: item["contentType"]
                                            .as_str()
                                            .map(String::from),
                                    })
                                }
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                BodyType::Multipart(parts)
            }
            "graphql" => {
                let gql = &body_val["graphql"];
                BodyType::GraphQL {
                    query: gql["query"].as_str().unwrap_or("").to_string(),
                    variables: gql["variables"].as_str().unwrap_or("").to_string(),
                }
            }
            _ => BodyType::None,
        };
    }

    if let Some(script) = req_val.get("script") {
        if let Some(pre) = script["req"].as_str() {
            req.scripts.pre_request = pre.to_string();
        }
        if let Some(res) = script["res"].as_str() {
            req.scripts.post_response = res.to_string();
        }
    }
    if let Some(tests) = req_val["tests"].as_str() {
        req.scripts.tests = tests.to_string();
    }

    if let Some(assertions) = req_val["assertions"].as_array() {
        for a in assertions {
            if let (Some(expr), Some(rhs)) = (a["name"].as_str(), a["value"].as_str()) {
                let enabled = a["enabled"].as_bool().unwrap_or(true);
                let expr_key = if enabled {
                    expr.to_string()
                } else {
                    format!("~{expr}")
                };
                if let Some(rule) = parse_assertion_kv(&expr_key, rhs) {
                    req.scripts.assertions.push(rule);
                }
            }
        }
    }

    if let Some(docs) = req_val["docs"].as_str() {
        if !docs.trim().is_empty() {
            req.description = Some(docs.to_string());
        }
    }

    Some(req)
}

fn parse_bruno_json_auth(auth_val: &Value) -> AuthConfig {
    let mode = auth_val["mode"].as_str().unwrap_or("inherit");
    match mode {
        "none" => AuthConfig::None,
        "bearer" => AuthConfig::Bearer {
            token: auth_val["bearer"]["token"]
                .as_str()
                .unwrap_or("")
                .to_string(),
        },
        "basic" => AuthConfig::Basic {
            username: auth_val["basic"]["username"]
                .as_str()
                .unwrap_or("")
                .to_string(),
            password: auth_val["basic"]["password"]
                .as_str()
                .unwrap_or("")
                .to_string(),
        },
        "apikey" => AuthConfig::ApiKey {
            key: auth_val["apikey"]["key"].as_str().unwrap_or("").to_string(),
            value: auth_val["apikey"]["value"]
                .as_str()
                .unwrap_or("")
                .to_string(),
            in_header: auth_val["apikey"]["placement"].as_str() != Some("query"),
        },
        "awsv4" => AuthConfig::AwsSigV4 {
            use_profile: auth_val["awsv4"]["profileName"]
                .as_str()
                .is_some_and(|s| !s.is_empty()),
            profile: auth_val["awsv4"]["profileName"]
                .as_str()
                .unwrap_or("")
                .to_string(),
            credentials_path: None,
            access_key: auth_val["awsv4"]["accessKeyId"]
                .as_str()
                .unwrap_or("")
                .to_string(),
            secret_key: auth_val["awsv4"]["secretAccessKey"]
                .as_str()
                .unwrap_or("")
                .to_string(),
            region: auth_val["awsv4"]["region"]
                .as_str()
                .unwrap_or("")
                .to_string(),
            service: auth_val["awsv4"]["service"]
                .as_str()
                .unwrap_or("")
                .to_string(),
            session_token: auth_val["awsv4"]["sessionToken"]
                .as_str()
                .filter(|s| !s.is_empty())
                .map(String::from),
        },
        "digest" => AuthConfig::Digest {
            username: auth_val["digest"]["username"]
                .as_str()
                .unwrap_or("")
                .to_string(),
            password: auth_val["digest"]["password"]
                .as_str()
                .unwrap_or("")
                .to_string(),
            realm: None,
            nonce: None,
            qop: None,
            algorithm: None,
        },
        "ntlm" => AuthConfig::Ntlm {
            username: auth_val["ntlm"]["username"]
                .as_str()
                .unwrap_or("")
                .to_string(),
            password: auth_val["ntlm"]["password"]
                .as_str()
                .unwrap_or("")
                .to_string(),
            domain: auth_val["ntlm"]["domain"]
                .as_str()
                .unwrap_or("")
                .to_string(),
            workstation: String::new(),
        },
        "oauth2" => {
            let o2 = &auth_val["oauth2"];
            AuthConfig::OAuth2 {
                grant_type: o2["grantType"]
                    .as_str()
                    .unwrap_or("client_credentials")
                    .to_string(),
                access_token: o2["accessToken"].as_str().unwrap_or("").to_string(),
                token_url: o2["accessTokenUrl"].as_str().map(String::from),
                client_id: o2["clientId"].as_str().map(String::from),
                client_secret: o2["clientSecret"].as_str().map(String::from),
                auth_url: o2["authorizationUrl"].as_str().map(String::from),
                redirect_uri: o2["callbackUrl"].as_str().map(String::from),
                scope: o2["scope"].as_str().map(String::from),
                username: o2["username"].as_str().map(String::from),
                password: o2["password"].as_str().map(String::from),
                refresh_token: o2["refreshToken"].as_str().map(String::from),
                expires_at: None,
                use_pkce: o2["pkce"].as_bool().unwrap_or(false),
                auto_refresh: false,
            }
        }
        _ => AuthConfig::Inherit,
    }
}

// ---------------------------------------------------------------------------
// Low-level `.bru` DSL block parser
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
struct BruBlock<'a> {
    name: &'a str,
    delimiter: char, // '{' or '['
    body: &'a str,
}

/// Parses top-level `name { ... }` and `name [ ... ]` blocks in a `.bru` file.
/// Correctly tracks braces/brackets inside strings and `'''` / `"""` / `{` nesting.
fn parse_bru_blocks(input: &str) -> Vec<BruBlock<'_>> {
    let mut blocks = Vec::new();
    let bytes = input.as_bytes();
    let len = bytes.len();
    let mut i = 0;

    while i < len {
        // Skip whitespace and comments
        while i < len && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= len {
            break;
        }
        if bytes[i..].starts_with(b"//") || bytes[i] == b'#' {
            while i < len && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }

        // Read block name up to '{' or '[' or newline
        let name_start = i;
        while i < len && bytes[i] != b'{' && bytes[i] != b'[' && bytes[i] != b'\n' {
            i += 1;
        }
        if i >= len || bytes[i] == b'\n' {
            i += 1;
            continue;
        }

        let name = input[name_start..i].trim();
        let open_ch = bytes[i] as char;
        let close_ch = if open_ch == '{' { '}' } else { ']' };
        i += 1;
        let body_start = i;

        let mut depth = 1usize;
        let mut in_single = false;
        let mut in_double = false;
        let mut in_triple_single = false;
        let mut escaped = false;

        while i < len && depth > 0 {
            let b = bytes[i];
            if escaped {
                escaped = false;
                i += 1;
                continue;
            }
            if b == b'\\' && (in_single || in_double || in_triple_single) {
                escaped = true;
                i += 1;
                continue;
            }
            if !in_single && !in_double && bytes[i..].starts_with(b"'''") {
                in_triple_single = !in_triple_single;
                i += 3;
                continue;
            }
            if !in_triple_single {
                if b == b'\'' && !in_double {
                    in_single = !in_single;
                    i += 1;
                    continue;
                }
                if b == b'"' && !in_single {
                    in_double = !in_double;
                    i += 1;
                    continue;
                }
            }
            if !in_single && !in_double && !in_triple_single {
                if b as char == open_ch {
                    depth += 1;
                } else if b as char == close_ch {
                    depth -= 1;
                    if depth == 0 {
                        let body = &input[body_start..i];
                        blocks.push(BruBlock {
                            name,
                            delimiter: open_ch,
                            body,
                        });
                        i += 1;
                        break;
                    }
                }
            }
            i += 1;
        }
    }

    blocks
}

fn find_block<'a>(blocks: &[BruBlock<'a>], name: &str) -> Option<&'a str> {
    blocks
        .iter()
        .find(|b| b.delimiter == '{' && b.name.eq_ignore_ascii_case(name))
        .map(|b| b.body)
}

fn find_array_block<'a>(blocks: &[BruBlock<'a>], name: &str) -> Option<&'a str> {
    blocks
        .iter()
        .find(|b| b.delimiter == '[' && b.name.eq_ignore_ascii_case(name))
        .map(|b| b.body)
}

fn parse_bru_meta(blocks: &[BruBlock<'_>]) -> Option<(String, Option<usize>, String)> {
    let body = find_block(blocks, "meta")?;
    let mut name = String::new();
    let mut seq = None;
    let mut req_type = String::new();
    for (k, v, _) in parse_kv_lines(body) {
        match k.as_str() {
            "name" => name = v,
            "seq" => seq = v.parse::<usize>().ok(),
            "type" => req_type = v,
            _ => {}
        }
    }
    Some((name, seq, req_type))
}

fn parse_bru_kv_block_named(blocks: &[BruBlock<'_>], name: &str) -> Vec<(String, String, bool)> {
    find_block(blocks, name)
        .map(parse_kv_lines)
        .unwrap_or_default()
}

/// Parses `key: value` and `~key: value` lines, including `''' ... '''` multiline values.
fn parse_kv_lines(body: &str) -> Vec<(String, String, bool)> {
    let mut out = Vec::new();
    let lines: Vec<&str> = body.lines().collect();
    let mut idx = 0;

    while idx < lines.len() {
        let raw_line = lines[idx].trim();
        idx += 1;
        if raw_line.is_empty() || raw_line.starts_with("//") || raw_line.starts_with('#') {
            continue;
        }

        let Some((raw_key, raw_val)) = raw_line.split_once(':') else {
            continue;
        };
        let trimmed_key = raw_key.trim();
        let (enabled, key) = if let Some(rest) = trimmed_key.strip_prefix('~') {
            (false, rest.trim().to_string())
        } else {
            (true, trimmed_key.to_string())
        };
        if key.is_empty() {
            continue;
        }

        let val_trim = raw_val.trim();
        if let Some(after_open) = val_trim.strip_prefix("'''") {
            // Multiline ''' ... ''' block
            if let Some(end_pos) = after_open.find("'''") {
                out.push((key, after_open[..end_pos].to_string(), enabled));
            } else {
                let mut buf = String::new();
                if !after_open.is_empty() {
                    buf.push_str(after_open);
                }
                while idx < lines.len() {
                    let next = lines[idx];
                    idx += 1;
                    if let Some(end_pos) = next.find("'''") {
                        if !buf.is_empty() {
                            buf.push('\n');
                        }
                        buf.push_str(&next[..end_pos]);
                        break;
                    }
                    if !buf.is_empty() {
                        buf.push('\n');
                    }
                    buf.push_str(next);
                }
                out.push((key, dedent_block(&buf), enabled));
            }
        } else {
            out.push((key, unquote_bru_value(val_trim), enabled));
        }
    }

    out
}

fn unquote_bru_value(s: &str) -> String {
    let t = s.trim();
    if (t.starts_with('"') && t.ends_with('"') && t.len() >= 2)
        || (t.starts_with('\'') && t.ends_with('\'') && t.len() >= 2)
    {
        t[1..t.len() - 1].to_string()
    } else {
        t.to_string()
    }
}

fn dedent_block(body: &str) -> String {
    let lines: Vec<&str> = body.lines().collect();
    let non_empty: Vec<&str> = lines
        .iter()
        .copied()
        .filter(|l| !l.trim().is_empty())
        .collect();
    if non_empty.is_empty() {
        return String::new();
    }
    let min_indent = non_empty
        .iter()
        .map(|l| l.len() - l.trim_start().len())
        .min()
        .unwrap_or(0);

    let trimmed_lines: Vec<&str> = lines
        .iter()
        .map(|l| {
            if l.len() >= min_indent {
                &l[min_indent..]
            } else {
                l.trim()
            }
        })
        .collect();

    trimmed_lines.join("\n").trim().to_string()
}

fn parse_bru_auth(blocks: &[BruBlock<'_>]) -> AuthConfig {
    let mut mode = String::new();
    if let Some(auth_block) = find_block(blocks, "auth") {
        for (k, v, _) in parse_kv_lines(auth_block) {
            if k == "mode" {
                mode = v.to_lowercase();
            }
        }
    }
    parse_bru_auth_with_hint(blocks, &mode)
}

fn parse_bru_auth_with_hint(blocks: &[BruBlock<'_>], mode_hint: &str) -> AuthConfig {
    let mode = if !mode_hint.is_empty() {
        mode_hint.to_string()
    } else if find_block(blocks, "auth:bearer").is_some() {
        "bearer".to_string()
    } else if find_block(blocks, "auth:basic").is_some() {
        "basic".to_string()
    } else if find_block(blocks, "auth:apikey").is_some() {
        "apikey".to_string()
    } else if find_block(blocks, "auth:awsv4").is_some() {
        "awsv4".to_string()
    } else if find_block(blocks, "auth:oauth2").is_some() {
        "oauth2".to_string()
    } else if find_block(blocks, "auth:digest").is_some() {
        "digest".to_string()
    } else if find_block(blocks, "auth:ntlm").is_some() {
        "ntlm".to_string()
    } else {
        "inherit".to_string()
    };

    match mode.as_str() {
        "none" => AuthConfig::None,
        "bearer" => {
            let mut token = String::new();
            for (k, v, _) in parse_bru_kv_block_named(blocks, "auth:bearer") {
                if k == "token" {
                    token = v;
                }
            }
            AuthConfig::Bearer { token }
        }
        "basic" => {
            let mut username = String::new();
            let mut password = String::new();
            for (k, v, _) in parse_bru_kv_block_named(blocks, "auth:basic") {
                match k.as_str() {
                    "username" => username = v,
                    "password" => password = v,
                    _ => {}
                }
            }
            AuthConfig::Basic { username, password }
        }
        "apikey" => {
            let mut key = String::new();
            let mut value = String::new();
            let mut in_header = true;
            for (k, v, _) in parse_bru_kv_block_named(blocks, "auth:apikey") {
                match k.as_str() {
                    "key" => key = v,
                    "value" => value = v,
                    "placement" => in_header = !v.eq_ignore_ascii_case("query"),
                    _ => {}
                }
            }
            AuthConfig::ApiKey {
                key,
                value,
                in_header,
            }
        }
        "awsv4" => {
            let mut access_key = String::new();
            let mut secret_key = String::new();
            let mut session_token = None;
            let mut service = String::new();
            let mut region = String::new();
            let mut profile = String::new();
            for (k, v, _) in parse_bru_kv_block_named(blocks, "auth:awsv4") {
                match k.as_str() {
                    "accessKeyId" => access_key = v,
                    "secretAccessKey" => secret_key = v,
                    "sessionToken" if !v.is_empty() => session_token = Some(v),
                    "service" => service = v,
                    "region" => region = v,
                    "profileName" => profile = v,
                    _ => {}
                }
            }
            AuthConfig::AwsSigV4 {
                use_profile: !profile.is_empty(),
                profile,
                credentials_path: None,
                access_key,
                secret_key,
                region,
                service,
                session_token,
            }
        }
        "digest" => {
            let mut username = String::new();
            let mut password = String::new();
            for (k, v, _) in parse_bru_kv_block_named(blocks, "auth:digest") {
                match k.as_str() {
                    "username" => username = v,
                    "password" => password = v,
                    _ => {}
                }
            }
            AuthConfig::Digest {
                username,
                password,
                realm: None,
                nonce: None,
                qop: None,
                algorithm: None,
            }
        }
        "ntlm" => {
            let mut username = String::new();
            let mut password = String::new();
            let mut domain = String::new();
            for (k, v, _) in parse_bru_kv_block_named(blocks, "auth:ntlm") {
                match k.as_str() {
                    "username" => username = v,
                    "password" => password = v,
                    "domain" => domain = v,
                    _ => {}
                }
            }
            AuthConfig::Ntlm {
                username,
                password,
                domain,
                workstation: String::new(),
            }
        }
        "oauth2" => {
            let mut grant_type = "client_credentials".to_string();
            let mut access_token = String::new();
            let mut token_url = None;
            let mut client_id = None;
            let mut client_secret = None;
            let mut auth_url = None;
            let mut redirect_uri = None;
            let mut scope = None;
            let mut username = None;
            let mut password = None;
            let mut refresh_token = None;
            let mut use_pkce = false;
            for (k, v, _) in parse_bru_kv_block_named(blocks, "auth:oauth2") {
                match k.as_str() {
                    "grant_type" => grant_type = v,
                    "access_token" => access_token = v,
                    "access_token_url" => token_url = Some(v),
                    "client_id" => client_id = Some(v),
                    "client_secret" => client_secret = Some(v),
                    "authorization_url" => auth_url = Some(v),
                    "callback_url" => redirect_uri = Some(v),
                    "scope" => scope = Some(v),
                    "username" => username = Some(v),
                    "password" => password = Some(v),
                    "refresh_token" => refresh_token = Some(v),
                    "pkce" => use_pkce = v == "true",
                    _ => {}
                }
            }
            AuthConfig::OAuth2 {
                grant_type,
                access_token,
                token_url,
                client_id,
                client_secret,
                auth_url,
                redirect_uri,
                scope,
                username,
                password,
                refresh_token,
                expires_at: None,
                use_pkce,
                auto_refresh: false,
            }
        }
        _ => AuthConfig::Inherit,
    }
}

fn parse_bru_body(blocks: &[BruBlock<'_>], hint: &str) -> BodyType {
    if hint == "none" {
        return BodyType::None;
    }

    let allow = |expected: &str| hint == expected || hint.is_empty();

    if allow("json") {
        if let Some(block) = find_block(blocks, "body:json") {
            return BodyType::Json(dedent_block(block));
        }
    }
    if allow("xml") {
        if let Some(block) = find_block(blocks, "body:xml") {
            return BodyType::Xml(dedent_block(block));
        }
    }
    if allow("text") {
        if let Some(block) = find_block(blocks, "body:text") {
            return BodyType::Text(dedent_block(block));
        }
    }
    if allow("sparql") {
        if let Some(block) = find_block(blocks, "body:sparql") {
            return BodyType::Raw {
                content: dedent_block(block),
                content_type: Some("application/sparql-query".to_string()),
            };
        }
    }
    if allow("graphql") {
        if let Some(block) = find_block(blocks, "body:graphql") {
            let query = dedent_block(block);
            let variables = find_block(blocks, "body:graphql:vars")
                .map(dedent_block)
                .unwrap_or_default();
            return BodyType::GraphQL { query, variables };
        }
    }
    if allow("formurlencoded") && find_block(blocks, "body:form-urlencoded").is_some() {
        let items = parse_bru_kv_block_named(blocks, "body:form-urlencoded")
            .into_iter()
            .map(|(k, v, enabled)| ParamItem {
                key: k,
                value: v,
                enabled,
                description: None,
            })
            .collect();
        return BodyType::FormUrlEncoded(items);
    }
    if (hint == "multipartform" || hint.is_empty())
        && find_block(blocks, "body:multipart-form").is_some()
    {
        let parts = parse_bru_kv_block_named(blocks, "body:multipart-form")
            .into_iter()
            .filter(|(_, _, enabled)| *enabled)
            .map(|(k, v, _)| {
                if let Some(inner) = v.strip_prefix("@file(").and_then(|s| s.strip_suffix(')')) {
                    MultipartPart {
                        name: k,
                        value: None,
                        file_path: Some(inner.trim().to_string()),
                        content_type: None,
                    }
                } else {
                    MultipartPart {
                        name: k,
                        value: Some(v),
                        file_path: None,
                        content_type: None,
                    }
                }
            })
            .collect();
        return BodyType::Multipart(parts);
    }

    BodyType::None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_bru_request_handles_utf8_characters_without_panic() {
        let bru = r#"meta {
  name: Café 🚀
  type: http
  seq: 1
}

get {
  url: https://example.com/café
}

body:json {
  {
    "greeting": "héllo 日本語 🎉"
  }
}
"#;
        let req = parse_bru_request(bru, "fallback").expect("UTF-8 .bru should parse");
        assert_eq!(req.name, "Café 🚀");
        match req.body {
            BodyType::Json(s) => assert!(s.contains("héllo 日本語 🎉")),
            other => panic!("expected Json body, got {other:?}"),
        }
    }
}
