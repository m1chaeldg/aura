//! Postman Collection (v2.0 / v2.1) and Environment JSON importer.

use anyhow::{anyhow, Context, Result};
use aura_core::model::{
    AuraRequest, AuthConfig, BodyType, Collection, EnvironmentProfile, Folder, HeaderItem,
    HttpMethod, MultipartPart, ParamItem, RequestProtocol, VariableItem,
};
use serde_json::Value;
use std::collections::HashMap;

/// Result of importing a Postman collection (or environment).
#[derive(Debug, Clone)]
pub struct PostmanImportResult {
    pub collection: Option<Collection>,
    pub environments: Vec<EnvironmentProfile>,
}

/// Import a Postman Collection (v2.0 / v2.1) JSON string into a `Collection`.
pub fn import_postman_collection(json_str: &str) -> Result<Collection> {
    let root: Value =
        serde_json::from_str(json_str).context("Invalid JSON for Postman Collection")?;
    parse_postman_collection_value(&root)
}

/// Import either a Postman Collection JSON or a Postman Environment JSON.
pub fn import_postman_collection_with_envs(json_str: &str) -> Result<PostmanImportResult> {
    let root: Value = serde_json::from_str(json_str).context("Invalid JSON for Postman file")?;

    // Detect Postman Environment JSON (`_postman_variable_scope == "environment"` or `values` array without `item`)
    let is_env = root.get("_postman_variable_scope").and_then(|v| v.as_str()) == Some("environment")
        || (root.get("values").and_then(|v| v.as_array()).is_some()
            && root.get("item").is_none());

    if is_env {
        let env = parse_postman_environment_value(&root)?;
        return Ok(PostmanImportResult {
            collection: None,
            environments: vec![env],
        });
    }

    let collection = parse_postman_collection_value(&root)?;
    Ok(PostmanImportResult {
        collection: Some(collection),
        environments: Vec::new(),
    })
}

/// Import a Postman Environment JSON (`*.postman_environment.json`) into an `EnvironmentProfile`.
pub fn import_postman_environment(json_str: &str) -> Result<EnvironmentProfile> {
    let root: Value =
        serde_json::from_str(json_str).context("Invalid JSON for Postman Environment")?;
    parse_postman_environment_value(&root)
}

fn parse_postman_environment_value(root: &Value) -> Result<EnvironmentProfile> {
    let name = root["name"]
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("Imported Postman Environment")
        .to_string();

    let values = root["values"]
        .as_array()
        .ok_or_else(|| anyhow!("Postman Environment JSON missing 'values' array"))?;

    let mut variables = Vec::new();
    for v in values {
        if let Some(key) = v["key"].as_str() {
            let val = v["value"]
                .as_str()
                .map(String::from)
                .or_else(|| {
                    if v["value"].is_null() {
                        None
                    } else {
                        Some(v["value"].to_string())
                    }
                })
                .unwrap_or_default();
            let enabled = v["enabled"].as_bool().unwrap_or(true);
            let is_secret = v["type"].as_str() == Some("secret");
            variables.push(VariableItem {
                key: key.to_string(),
                value: val,
                enabled,
                is_secret,
            });
        }
    }

    Ok(EnvironmentProfile {
        id: uuid::Uuid::new_v4().to_string(),
        name,
        variables,
    })
}

fn parse_postman_collection_value(root: &Value) -> Result<Collection> {
    let name = root["info"]["name"]
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("Imported Postman Collection")
        .to_string();

    let auth = root
        .get("auth")
        .map(parse_postman_auth)
        .unwrap_or(AuthConfig::Inherit);

    let mut variables = HashMap::new();
    if let Some(vars) = root["variable"].as_array() {
        for v in vars {
            if v["disabled"].as_bool().unwrap_or(false) {
                continue;
            }
            if let Some(k) = v["key"].as_str() {
                let val = v["value"]
                    .as_str()
                    .map(String::from)
                    .unwrap_or_else(|| {
                        if v["value"].is_null() {
                            String::new()
                        } else {
                            v["value"].to_string()
                        }
                    });
                variables.insert(k.to_string(), val);
            }
        }
    }

    let mut collection = Collection {
        id: uuid::Uuid::new_v4().to_string(),
        name,
        auth,
        variables,
        requests: Vec::new(),
        folders: Vec::new(),
    };

    if let Some(items) = root["item"].as_array() {
        for item in items {
            process_item(item, &mut collection.requests, &mut collection.folders);
        }
    }

    Ok(collection)
}

fn process_item(item: &Value, requests: &mut Vec<AuraRequest>, folders: &mut Vec<Folder>) {
    let name = item["name"].as_str().unwrap_or("Untitled").to_string();

    // Check if it's a folder (contains "item" array)
    if let Some(sub_items) = item["item"].as_array() {
        let folder_auth = item
            .get("auth")
            .map(parse_postman_auth)
            .unwrap_or(AuthConfig::Inherit);

        let mut folder = Folder {
            id: uuid::Uuid::new_v4().to_string(),
            name,
            auth: folder_auth,
            requests: Vec::new(),
            subfolders: Vec::new(),
        };

        for sub in sub_items {
            process_item(sub, &mut folder.requests, &mut folder.subfolders);
        }

        folders.push(folder);
    } else if let Some(req_val) = item.get("request") {
        // It's a request item
        if let Some(mut req) = parse_postman_request(&name, req_val) {
            // Item-level events (prerequest, test)
            if let Some(events) = item.get("event").and_then(|e| e.as_array()) {
                apply_postman_events(&mut req, events);
            }
            requests.push(req);
        }
    }
}

fn parse_postman_request(name: &str, req_val: &Value) -> Option<AuraRequest> {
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

    let url_str = if let Some(url_obj) = req_val.get("url") {
        if let Some(raw) = url_obj.get("raw").and_then(|r| r.as_str()) {
            raw.to_string()
        } else if let Some(raw_s) = url_obj.as_str() {
            raw_s.to_string()
        } else {
            reconstruct_postman_url(url_obj)
        }
    } else {
        String::new()
    };

    let mut aura_req = AuraRequest::new(name, method, url_str);

    // Description
    if let Some(desc) = req_val["description"].as_str() {
        if !desc.trim().is_empty() {
            aura_req.description = Some(desc.to_string());
        }
    } else if let Some(desc_obj) = req_val["description"].get("content").and_then(|c| c.as_str()) {
        if !desc_obj.trim().is_empty() {
            aura_req.description = Some(desc_obj.to_string());
        }
    }

    // Auth
    if let Some(auth_val) = req_val.get("auth") {
        aura_req.auth = parse_postman_auth(auth_val);
        aura_req.settings.inherit_auth = matches!(aura_req.auth, AuthConfig::Inherit);
    }

    // Parse headers
    if let Some(headers_arr) = req_val["header"].as_array() {
        for h in headers_arr {
            if let Some(k) = h["key"].as_str() {
                let v = h["value"].as_str().unwrap_or("");
                let enabled = !h["disabled"].as_bool().unwrap_or(false);
                aura_req.headers.push(HeaderItem {
                    key: k.to_string(),
                    value: v.to_string(),
                    enabled,
                    description: h["description"].as_str().map(|s| s.to_string()),
                });
            }
        }
    }

    // Parse query params if present in URL
    if let Some(query_arr) = req_val["url"]["query"].as_array() {
        for q in query_arr {
            if let Some(k) = q["key"].as_str() {
                let v = q["value"].as_str().unwrap_or("");
                let enabled = !q["disabled"].as_bool().unwrap_or(false);
                aura_req.params.push(ParamItem {
                    key: k.to_string(),
                    value: v.to_string(),
                    enabled,
                    description: q["description"].as_str().map(|s| s.to_string()),
                });
            }
        }
    }

    // Parse path variables (`url.variable`)
    if let Some(var_arr) = req_val["url"]["variable"].as_array() {
        for v in var_arr {
            if let Some(k) = v["key"].as_str() {
                let val = v["value"].as_str().unwrap_or("").to_string();
                if v["disabled"].as_bool().unwrap_or(false) {
                    aura_req.disabled_variables.insert(k.to_string(), val);
                } else {
                    aura_req.variables.insert(k.to_string(), val);
                }
            }
        }
    }

    // Parse body
    if let Some(body_obj) = req_val.get("body") {
        let mode = body_obj["mode"].as_str().unwrap_or("");
        match mode {
            "raw" => {
                if let Some(raw) = body_obj["raw"].as_str() {
                    let lang = body_obj["options"]["raw"]["language"]
                        .as_str()
                        .unwrap_or("")
                        .to_lowercase();
                    aura_req.body = match lang.as_str() {
                        "xml" => BodyType::Xml(raw.to_string()),
                        "text" => BodyType::Text(raw.to_string()),
                        "html" => BodyType::Raw {
                            content: raw.to_string(),
                            content_type: Some("text/html".to_string()),
                        },
                        "javascript" => BodyType::Raw {
                            content: raw.to_string(),
                            content_type: Some("application/javascript".to_string()),
                        },
                        "json" => BodyType::Json(raw.to_string()),
                        _ => {
                            let trimmed = raw.trim_start();
                            if trimmed.starts_with('<') {
                                BodyType::Xml(raw.to_string())
                            } else if trimmed.starts_with('{') || trimmed.starts_with('[') {
                                BodyType::Json(raw.to_string())
                            } else {
                                BodyType::Json(raw.to_string())
                            }
                        }
                    };
                }
            }
            "urlencoded" => {
                if let Some(arr) = body_obj["urlencoded"].as_array() {
                    let mut items = Vec::new();
                    for item in arr {
                        if let Some(k) = item["key"].as_str() {
                            let v = item["value"].as_str().unwrap_or("");
                            items.push(ParamItem {
                                key: k.to_string(),
                                value: v.to_string(),
                                enabled: !item["disabled"].as_bool().unwrap_or(false),
                                description: item["description"].as_str().map(String::from),
                            });
                        }
                    }
                    aura_req.body = BodyType::FormUrlEncoded(items);
                }
            }
            "formdata" => {
                if let Some(arr) = body_obj["formdata"].as_array() {
                    let mut parts = Vec::new();
                    for item in arr {
                        if item["disabled"].as_bool().unwrap_or(false) {
                            continue;
                        }
                        if let Some(key) = item["key"].as_str() {
                            let ftype = item["type"].as_str().unwrap_or("text");
                            let content_type = item["contentType"].as_str().map(String::from);
                            if ftype == "file" {
                                let file_path = item["src"]
                                    .as_str()
                                    .map(String::from)
                                    .or_else(|| {
                                        item["src"]
                                            .as_array()
                                            .and_then(|a| a.first())
                                            .and_then(|v| v.as_str())
                                            .map(String::from)
                                    })
                                    .unwrap_or_default();
                                parts.push(MultipartPart {
                                    name: key.to_string(),
                                    value: None,
                                    file_path: Some(file_path),
                                    content_type,
                                });
                            } else {
                                parts.push(MultipartPart {
                                    name: key.to_string(),
                                    value: Some(item["value"].as_str().unwrap_or("").to_string()),
                                    file_path: None,
                                    content_type,
                                });
                            }
                        }
                    }
                    aura_req.body = BodyType::Multipart(parts);
                }
            }
            "graphql" => {
                let gql = &body_obj["graphql"];
                let query = gql["query"].as_str().unwrap_or("").to_string();
                let variables = gql["variables"].as_str().unwrap_or("").to_string();
                aura_req.protocol = RequestProtocol::Graphql;
                aura_req.body = BodyType::GraphQL { query, variables };
            }
            "file" => {
                let file_path = body_obj["file"]["src"].as_str().unwrap_or("").to_string();
                aura_req.body = BodyType::Binary {
                    file_path,
                    content_type: None,
                };
            }
            _ => {}
        }
    }

    Some(aura_req)
}

fn reconstruct_postman_url(url_obj: &Value) -> String {
    let protocol = url_obj["protocol"].as_str().unwrap_or("https");
    let host = url_obj["host"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str())
                .collect::<Vec<_>>()
                .join(".")
        })
        .or_else(|| url_obj["host"].as_str().map(String::from))
        .unwrap_or_default();
    if host.is_empty() {
        return String::new();
    }
    let path = url_obj["path"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str())
                .collect::<Vec<_>>()
                .join("/")
        })
        .or_else(|| url_obj["path"].as_str().map(String::from))
        .unwrap_or_default();
    if path.is_empty() {
        format!("{protocol}://{host}")
    } else {
        format!("{protocol}://{host}/{}", path.trim_start_matches('/'))
    }
}

fn apply_postman_events(req: &mut AuraRequest, events: &[Value]) {
    for ev in events {
        let listen = ev["listen"].as_str().unwrap_or("");
        let code = ev["script"]["exec"]
            .as_array()
            .map(|lines| {
                lines
                    .iter()
                    .filter_map(|l| l.as_str())
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .or_else(|| ev["script"]["exec"].as_str().map(String::from))
            .unwrap_or_default();

        if code.trim().is_empty() {
            continue;
        }
        match listen {
            "prerequest" => {
                if !req.scripts.pre_request.is_empty() {
                    req.scripts.pre_request.push('\n');
                }
                req.scripts.pre_request.push_str(&code);
            }
            "test" => {
                if !req.scripts.tests.is_empty() {
                    req.scripts.tests.push('\n');
                }
                req.scripts.tests.push_str(&code);
            }
            _ => {}
        }
    }
}

/// Postman auth arrays are `[{"key": "...", "value": "..."}]` (v2.1) or `{"key": "val"}` (v2.0).
fn postman_auth_kv(auth_val: &Value, section: &str, key: &str) -> String {
    let sec = &auth_val[section];
    if let Some(arr) = sec.as_array() {
        for entry in arr {
            if entry["key"].as_str() == Some(key) {
                if let Some(s) = entry["value"].as_str() {
                    return s.to_string();
                }
                if !entry["value"].is_null() {
                    return entry["value"].to_string();
                }
            }
        }
        String::new()
    } else if let Some(obj) = sec.as_object() {
        obj.get(key)
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string()
    } else {
        String::new()
    }
}

fn postman_auth_kv_opt(auth_val: &Value, section: &str, key: &str) -> Option<String> {
    let val = postman_auth_kv(auth_val, section, key);
    if val.is_empty() {
        None
    } else {
        Some(val)
    }
}

fn parse_postman_auth(auth_val: &Value) -> AuthConfig {
    let auth_type = auth_val["type"].as_str().unwrap_or("");
    match auth_type {
        "noauth" => AuthConfig::None,
        "bearer" => AuthConfig::Bearer {
            token: postman_auth_kv(auth_val, "bearer", "token"),
        },
        "basic" => AuthConfig::Basic {
            username: postman_auth_kv(auth_val, "basic", "username"),
            password: postman_auth_kv(auth_val, "basic", "password"),
        },
        "apikey" => {
            let key = postman_auth_kv(auth_val, "apikey", "key");
            let value = postman_auth_kv(auth_val, "apikey", "value");
            let placement = postman_auth_kv(auth_val, "apikey", "in");
            AuthConfig::ApiKey {
                key,
                value,
                in_header: !placement.eq_ignore_ascii_case("query"),
            }
        }
        "awsv4" => AuthConfig::AwsSigV4 {
            use_profile: false,
            profile: String::new(),
            credentials_path: None,
            access_key: postman_auth_kv(auth_val, "awsv4", "accessKey"),
            secret_key: postman_auth_kv(auth_val, "awsv4", "secretKey"),
            region: postman_auth_kv(auth_val, "awsv4", "region"),
            service: postman_auth_kv(auth_val, "awsv4", "service"),
            session_token: postman_auth_kv_opt(auth_val, "awsv4", "sessionToken"),
        },
        "digest" => AuthConfig::Digest {
            username: postman_auth_kv(auth_val, "digest", "username"),
            password: postman_auth_kv(auth_val, "digest", "password"),
            realm: postman_auth_kv_opt(auth_val, "digest", "realm"),
            nonce: postman_auth_kv_opt(auth_val, "digest", "nonce"),
            qop: postman_auth_kv_opt(auth_val, "digest", "qop"),
            algorithm: postman_auth_kv_opt(auth_val, "digest", "algorithm"),
        },
        "ntlm" => AuthConfig::Ntlm {
            username: postman_auth_kv(auth_val, "ntlm", "username"),
            password: postman_auth_kv(auth_val, "ntlm", "password"),
            domain: postman_auth_kv(auth_val, "ntlm", "domain"),
            workstation: postman_auth_kv(auth_val, "ntlm", "workstation"),
        },
        "oauth1" => AuthConfig::OAuth1 {
            consumer_key: postman_auth_kv(auth_val, "oauth1", "consumerKey"),
            consumer_secret: postman_auth_kv(auth_val, "oauth1", "consumerSecret"),
            token: postman_auth_kv(auth_val, "oauth1", "token"),
            token_secret: postman_auth_kv(auth_val, "oauth1", "tokenSecret"),
            signature_method: postman_auth_kv(auth_val, "oauth1", "signatureMethod"),
            callback_url: postman_auth_kv_opt(auth_val, "oauth1", "callback"),
            realm: postman_auth_kv_opt(auth_val, "oauth1", "realm"),
            add_to_query: postman_auth_kv(auth_val, "oauth1", "addParamsToHeader") == "false",
        },
        "oauth2" => AuthConfig::OAuth2 {
            grant_type: {
                let gt = postman_auth_kv(auth_val, "oauth2", "grant_type");
                if gt.is_empty() {
                    "client_credentials".to_string()
                } else {
                    gt
                }
            },
            access_token: postman_auth_kv(auth_val, "oauth2", "accessToken"),
            token_url: postman_auth_kv_opt(auth_val, "oauth2", "accessTokenUrl"),
            client_id: postman_auth_kv_opt(auth_val, "oauth2", "clientId"),
            client_secret: postman_auth_kv_opt(auth_val, "oauth2", "clientSecret"),
            auth_url: postman_auth_kv_opt(auth_val, "oauth2", "authUrl"),
            redirect_uri: postman_auth_kv_opt(auth_val, "oauth2", "redirect_uri"),
            scope: postman_auth_kv_opt(auth_val, "oauth2", "scope"),
            username: postman_auth_kv_opt(auth_val, "oauth2", "username"),
            password: postman_auth_kv_opt(auth_val, "oauth2", "password"),
            refresh_token: postman_auth_kv_opt(auth_val, "oauth2", "refreshToken"),
            expires_at: None,
            use_pkce: postman_auth_kv(auth_val, "oauth2", "grant_type") == "authorization_code_with_pkce",
            auto_refresh: false,
        },
        _ => AuthConfig::Inherit,
    }
}
