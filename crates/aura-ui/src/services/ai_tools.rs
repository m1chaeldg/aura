//! Read-only & validation tool engine for the in-app Aura AI Assistant.
//!
//! All tools here operate on an immutable `AiReadOnlyContext` snapshot (or read-only
//! workspace/git queries on background threads) so they can run inside the multi-step
//! AI tool loop without touching GPUI or mutating application state.

use crate::services::ai_service::is_sensitive_key;
use aura_core::codegen::{generate_snippet, CodegenLanguage};
use aura_core::cookies::CookieEntry;
use aura_core::mock::{MockHitLog, MockServerConfigFile};
use aura_core::model::{AuraRequest, AuraResponse, EnvironmentProfile};
use aura_core::templating::TemplateContext;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Maximum number of tool-call rounds permitted per user prompt.
pub const MAX_AI_TOOL_ROUNDS: usize = 6;

/// A single read/inspect tool invocation emitted by the AI in a ```aura-tool``` block.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AiToolCall {
    pub tool: String,
    #[serde(default)]
    pub args: serde_json::Value,
}

/// Compact trace entry recorded for each executed read/inspect tool call.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiToolTraceEntry {
    pub tool: String,
    pub summary: String,
    pub success: bool,
}

/// Summary of an open tab for read-only AI inspection.
#[derive(Debug, Clone)]
pub struct AiTabSummary {
    pub index: usize,
    pub name: String,
    pub method: String,
    pub url: String,
    pub file_path: Option<PathBuf>,
    pub request: AuraRequest,
}

/// Immutable snapshot of Aura workspace, request, environment, mock, cookie, and load state
/// passed to background read/inspect tools.
#[derive(Debug, Clone, Default)]
pub struct AiReadOnlyContext {
    pub workspace_root: Option<PathBuf>,
    pub collection_roots: Vec<(String, PathBuf)>,
    pub open_tabs: Vec<AiTabSummary>,
    pub active_tab_index: usize,
    pub active_request: Option<AuraRequest>,
    pub active_response: Option<AuraResponse>,
    pub environments: Vec<(PathBuf, EnvironmentProfile)>,
    pub active_env_id: Option<String>,
    pub mock_config: MockServerConfigFile,
    pub mock_active_profile: String,
    pub mock_available_profiles: Vec<String>,
    pub mock_running: bool,
    pub mock_host_port: String,
    pub mock_hits: Vec<MockHitLog>,
    pub cookies: Vec<CookieEntry>,
    pub load_profiles: Vec<String>,
    pub available_commands: Vec<(String, String)>,
    pub redact_secrets: bool,
}

/// Extracts `aura-tool` fenced JSON blocks from a model response and returns
/// `(cleaned_display_text, parsed_tool_calls)`.
pub fn parse_tool_calls(raw: &str) -> (String, Vec<AiToolCall>) {
    let mut calls = Vec::new();
    let mut display = String::with_capacity(raw.len());
    let mut remaining = raw;

    while let Some(start_idx) = remaining.find("```aura-tool") {
        display.push_str(&remaining[..start_idx]);
        let after_fence = &remaining[start_idx + "```aura-tool".len()..];
        let after_newline = after_fence
            .strip_prefix("\r\n")
            .or_else(|| after_fence.strip_prefix('\n'))
            .unwrap_or(after_fence);
        if let Some(end_idx) = after_newline.find("```") {
            let json_block = after_newline[..end_idx].trim();
            if let Ok(single) = serde_json::from_str::<AiToolCall>(json_block) {
                calls.push(single);
            } else if let Ok(many) = serde_json::from_str::<Vec<AiToolCall>>(json_block) {
                calls.extend(many);
            } else {
                display.push_str("```aura-tool\n");
                display.push_str(json_block);
                display.push_str("\n```");
            }
            remaining = &after_newline[end_idx + 3..];
        } else {
            display.push_str(&remaining[start_idx..]);
            remaining = "";
            break;
        }
    }
    display.push_str(remaining);
    (display.trim().to_string(), calls)
}

/// Executes a single read/inspect/validate tool against `ctx`, returning
/// `(tool_output_for_model, trace_entry_for_ui)`.
pub fn execute_read_tool(ctx: &AiReadOnlyContext, call: &AiToolCall) -> (String, AiToolTraceEntry) {
    let tool = call.tool.trim();
    match tool {
        "list_workspace_requests" => tool_list_workspace_requests(ctx),
        "read_request" => tool_read_request(ctx, &call.args),
        "list_environments" => tool_list_environments(ctx),
        "read_environment_toml" => tool_read_environment_toml(ctx, &call.args),
        "list_mock_rules" => tool_list_mock_rules(ctx),
        "read_mock_toml" => tool_read_mock_toml(ctx, &call.args),
        "get_mock_logs" => tool_get_mock_logs(ctx),
        "validate_aura_spec" => tool_validate_aura_spec(&call.args),
        "validate_mock_toml" => tool_validate_mock_toml(&call.args),
        "validate_env_toml" => tool_validate_env_toml(&call.args),
        "generate_codegen" => tool_generate_codegen(ctx, &call.args),
        "list_cookies" => tool_list_cookies(ctx),
        "get_git_status" => tool_get_git_status(ctx),
        "get_git_diff" => tool_get_git_diff(ctx, &call.args),
        "list_load_profiles" => tool_list_load_profiles(ctx),
        "list_commands" => tool_list_commands(ctx),
        other => (
            format!("Unknown tool '{other}'. Check the tool catalog in the system prompt."),
            AiToolTraceEntry {
                tool: other.to_string(),
                summary: format!("Unknown tool '{other}'"),
                success: false,
            },
        ),
    }
}

fn tool_list_workspace_requests(ctx: &AiReadOnlyContext) -> (String, AiToolTraceEntry) {
    let mut out = String::new();
    out.push_str("### Open Tabs\n");
    if ctx.open_tabs.is_empty() {
        out.push_str("(none)\n");
    } else {
        for tab in &ctx.open_tabs {
            let marker = if tab.index == ctx.active_tab_index {
                " [ACTIVE]"
            } else {
                ""
            };
            let path_str = tab
                .file_path
                .as_ref()
                .map(|p| format!(" ({})", p.display()))
                .unwrap_or_default();
            out.push_str(&format!(
                "- [{}] {} {} — {}{}{}\n",
                tab.index, tab.method, tab.url, tab.name, path_str, marker
            ));
        }
    }

    let mut disk_count = 0usize;
    out.push_str("\n### Collection `.aura` Files\n");
    for (col_name, col_root) in &ctx.collection_roots {
        out.push_str(&format!("Collection `{col_name}` ({}):\n", col_root.display()));
        let mut files = Vec::new();
        collect_aura_files_recursive(col_root, col_root, &mut files, 120);
        disk_count += files.len();
        if files.is_empty() {
            out.push_str("  (no .aura files)\n");
        } else {
            for rel in files {
                out.push_str(&format!("  - {}\n", rel.display()));
            }
        }
    }

    let summary = format!(
        "Listed {} open tab(s) and {} .aura file(s)",
        ctx.open_tabs.len(),
        disk_count
    );
    (
        out,
        AiToolTraceEntry {
            tool: "list_workspace_requests".to_string(),
            summary,
            success: true,
        },
    )
}

fn collect_aura_files_recursive(root: &Path, dir: &Path, out: &mut Vec<PathBuf>, limit: usize) {
    if out.len() >= limit {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    paths.sort();
    for p in paths {
        if out.len() >= limit {
            break;
        }
        let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
        if name.starts_with('.') || name == "target" {
            continue;
        }
        if p.is_dir() {
            collect_aura_files_recursive(root, &p, out, limit);
        } else if p.extension().and_then(|s| s.to_str()) == Some("aura") {
            let rel = p.strip_prefix(root).unwrap_or(&p).to_path_buf();
            out.push(rel);
        }
    }
}

fn tool_read_request(
    ctx: &AiReadOnlyContext,
    args: &serde_json::Value,
) -> (String, AiToolTraceEntry) {
    if let Some(tab_idx) = args.get("tab_index").and_then(|v| v.as_u64()) {
        if let Some(tab) = ctx.open_tabs.iter().find(|t| t.index == tab_idx as usize) {
            let spec = aura_parser::request_to_spec(&tab.request);
            let out = format_redacted_spec(&tab.name, &spec, ctx.redact_secrets);
            return (
                out,
                AiToolTraceEntry {
                    tool: "read_request".to_string(),
                    summary: format!("Read tab [{tab_idx}] '{}'", tab.name),
                    success: true,
                },
            );
        }
        return (
            format!("Tab index {tab_idx} not found."),
            AiToolTraceEntry {
                tool: "read_request".to_string(),
                summary: format!("Tab {tab_idx} not found"),
                success: false,
            },
        );
    }

    if let Some(path_str) = args.get("path").and_then(|v| v.as_str()) {
        let candidate = resolve_workspace_file(ctx, path_str);
        if let Some(full_path) = candidate {
            match std::fs::read_to_string(&full_path) {
                Ok(raw) => {
                    let name = full_path
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or(path_str);
                    let out = format_redacted_spec(name, &raw, ctx.redact_secrets);
                    return (
                        out,
                        AiToolTraceEntry {
                            tool: "read_request".to_string(),
                            summary: format!("Read {}", full_path.display()),
                            success: true,
                        },
                    );
                }
                Err(e) => {
                    return (
                        format!("Failed to read {}: {e}", full_path.display()),
                        AiToolTraceEntry {
                            tool: "read_request".to_string(),
                            summary: format!("Failed reading {path_str}"),
                            success: false,
                        },
                    );
                }
            }
        }
        return (
            format!("File '{path_str}' not found inside workspace collections."),
            AiToolTraceEntry {
                tool: "read_request".to_string(),
                summary: format!("File '{path_str}' not found"),
                success: false,
            },
        );
    }

    if let Some(req) = &ctx.active_request {
        let spec = aura_parser::request_to_spec(req);
        let out = format_redacted_spec(&req.name, &spec, ctx.redact_secrets);
        return (
            out,
            AiToolTraceEntry {
                tool: "read_request".to_string(),
                summary: format!("Read active request '{}'", req.name),
                success: true,
            },
        );
    }

    (
        "No active request and no path/tab_index provided.".to_string(),
        AiToolTraceEntry {
            tool: "read_request".to_string(),
            summary: "No active request".to_string(),
            success: false,
        },
    )
}

fn format_redacted_spec(name: &str, spec: &str, redact: bool) -> String {
    if !redact {
        return format!("### Request: {name}\n```toml\n{spec}\n```");
    }
    let mut lines = Vec::new();
    for line in spec.lines() {
        let trimmed = line.trim();
        if let Some((k, _)) = trimmed.split_once('=') {
            if is_sensitive_key(k.trim()) {
                lines.push(format!("{} = \"[REDACTED]\"", k.trim()));
                continue;
            }
        }
        lines.push(line.to_string());
    }
    format!("### Request: {name}\n```toml\n{}\n```", lines.join("\n"))
}

fn resolve_workspace_file(ctx: &AiReadOnlyContext, raw_path: &str) -> Option<PathBuf> {
    let p = Path::new(raw_path);
    if p.is_absolute() && p.exists() {
        // Only allow paths inside workspace or collection roots.
        let in_ws = ctx
            .workspace_root
            .as_ref()
            .is_some_and(|r| p.starts_with(r));
        let in_col = ctx
            .collection_roots
            .iter()
            .any(|(_, r)| p.starts_with(r));
        if in_ws || in_col {
            return Some(p.to_path_buf());
        }
        return None;
    }
    for (_, col_root) in &ctx.collection_roots {
        let joined = col_root.join(p);
        if joined.exists() {
            return Some(joined);
        }
    }
    if let Some(ws) = &ctx.workspace_root {
        let joined = ws.join(p);
        if joined.exists() {
            return Some(joined);
        }
    }
    None
}

fn tool_list_environments(ctx: &AiReadOnlyContext) -> (String, AiToolTraceEntry) {
    if ctx.environments.is_empty() {
        return (
            "No environments loaded in workspace.".to_string(),
            AiToolTraceEntry {
                tool: "list_environments".to_string(),
                summary: "0 environments".to_string(),
                success: true,
            },
        );
    }

    let mut out = String::from("### Environments\n");
    for (path, env) in &ctx.environments {
        let active = ctx
            .active_env_id
            .as_deref()
            .is_some_and(|id| id == env.id);
        out.push_str(&format!(
            "- **{}** (id: `{}`, path: `{}`){}\n",
            env.name,
            env.id,
            path.display(),
            if active { " [ACTIVE]" } else { "" }
        ));
        for v in &env.variables {
            let val = if ctx.redact_secrets && (v.is_secret || is_sensitive_key(&v.key)) {
                "[REDACTED]"
            } else {
                v.value.as_str()
            };
            let enabled_tag = if v.enabled { "" } else { " (disabled)" };
            out.push_str(&format!("    - {} = {}{}\n", v.key, val, enabled_tag));
        }
    }

    let summary = format!("Listed {} environment(s)", ctx.environments.len());
    (
        out,
        AiToolTraceEntry {
            tool: "list_environments".to_string(),
            summary,
            success: true,
        },
    )
}

fn tool_read_environment_toml(
    ctx: &AiReadOnlyContext,
    args: &serde_json::Value,
) -> (String, AiToolTraceEntry) {
    let name_or_id = args.get("name").and_then(|v| v.as_str());
    let target = if let Some(q) = name_or_id {
        ctx.environments
            .iter()
            .find(|(_, e)| e.name.eq_ignore_ascii_case(q) || e.id == q)
    } else {
        ctx.environments
            .iter()
            .find(|(_, e)| ctx.active_env_id.as_deref() == Some(e.id.as_str()))
            .or_else(|| ctx.environments.first())
    };

    let Some((path, env)) = target else {
        return (
            "Requested environment not found.".to_string(),
            AiToolTraceEntry {
                tool: "read_environment_toml".to_string(),
                summary: "Environment not found".to_string(),
                success: false,
            },
        );
    };

    let mut safe_env = env.clone();
    if ctx.redact_secrets {
        for v in &mut safe_env.variables {
            if v.is_secret || is_sensitive_key(&v.key) {
                v.value = "[REDACTED]".to_string();
            }
        }
    }
    match aura_sync::environment_to_toml(&safe_env) {
        Ok(toml_str) => (
            format!(
                "### Environment `{}` ({})\n```toml\n{}\n```",
                safe_env.name,
                path.display(),
                toml_str
            ),
            AiToolTraceEntry {
                tool: "read_environment_toml".to_string(),
                summary: format!("Read env TOML '{}'", safe_env.name),
                success: true,
            },
        ),
        Err(e) => (
            format!("Failed to serialize environment TOML: {e}"),
            AiToolTraceEntry {
                tool: "read_environment_toml".to_string(),
                summary: "Failed to serialize env TOML".to_string(),
                success: false,
            },
        ),
    }
}

fn tool_list_mock_rules(ctx: &AiReadOnlyContext) -> (String, AiToolTraceEntry) {
    let mut out = format!(
        "### Mock Server\n- Running: {}\n- Address: {}\n- Active Profile: `{}`\n- Available Profiles: {}\n- Unmatched Policy: `{:?}`\n\n### Routes ({})\n",
        ctx.mock_running,
        ctx.mock_host_port,
        ctx.mock_active_profile,
        ctx.mock_available_profiles.join(", "),
        ctx.mock_config.unmatched,
        ctx.mock_config.routes.len()
    );

    for (idx, r) in ctx.mock_config.routes.iter().enumerate() {
        let methods = if r.rule.methods.is_empty() {
            "ANY".to_string()
        } else {
            r.rule.methods.join(",")
        };
        out.push_str(&format!(
            "- [{}] {} {} `{}` -> HTTP {} (enabled: {}, mode: {:?}, delay: {}ms)\n",
            idx,
            r.name,
            methods,
            r.rule.path.display_value(),
            r.response.status,
            r.enabled,
            r.response.mode,
            r.response.delay_ms.unwrap_or(0)
        ));
    }

    if !ctx.mock_config.datasets.is_empty() {
        out.push_str("\n### Datasets\n");
        for ds in &ctx.mock_config.datasets {
            out.push_str(&format!("- `{}`\n", ds.name));
        }
    }

    let summary = format!(
        "Listed {} mock rule(s) (profile: {})",
        ctx.mock_config.routes.len(),
        ctx.mock_active_profile
    );
    (
        out,
        AiToolTraceEntry {
            tool: "list_mock_rules".to_string(),
            summary,
            success: true,
        },
    )
}

fn tool_read_mock_toml(
    ctx: &AiReadOnlyContext,
    args: &serde_json::Value,
) -> (String, AiToolTraceEntry) {
    if let Some(profile) = args.get("profile").and_then(|v| v.as_str()) {
        for (_, col_root) in &ctx.collection_roots {
            let candidate = col_root.join("mocks").join(format!("{profile}.toml"));
            if candidate.exists() {
                if let Ok(raw) = std::fs::read_to_string(&candidate) {
                    return (
                        format!("### Mock Profile `{profile}`\n```toml\n{raw}\n```"),
                        AiToolTraceEntry {
                            tool: "read_mock_toml".to_string(),
                            summary: format!("Read mock profile '{profile}'"),
                            success: true,
                        },
                    );
                }
            }
        }
    }

    match ctx.mock_config.to_toml_pretty() {
        Ok(toml_str) => (
            format!(
                "### Active Mock Config (`{}`)\n```toml\n{}\n```",
                ctx.mock_active_profile, toml_str
            ),
            AiToolTraceEntry {
                tool: "read_mock_toml".to_string(),
                summary: format!("Read active mock TOML '{}'", ctx.mock_active_profile),
                success: true,
            },
        ),
        Err(e) => (
            format!("Failed to serialize mock config to TOML: {e}"),
            AiToolTraceEntry {
                tool: "read_mock_toml".to_string(),
                summary: "Failed to serialize mock TOML".to_string(),
                success: false,
            },
        ),
    }
}

fn tool_get_mock_logs(ctx: &AiReadOnlyContext) -> (String, AiToolTraceEntry) {
    let mut out = format!(
        "### Mock Server Status\n- Running: {}\n- Address: {}\n- Recent Hits ({}):\n",
        ctx.mock_running,
        ctx.mock_host_port,
        ctx.mock_hits.len()
    );
    for hit in ctx.mock_hits.iter().rev().take(25) {
        out.push_str(&format!(
            "- [{}] {} {} -> {} ({:?}, {}ms)\n",
            hit.timestamp,
            hit.method,
            hit.path,
            hit.status,
            hit.matched_route,
            hit.duration_ms
        ));
    }
    let summary = format!("Read {} mock hit log(s)", ctx.mock_hits.len());
    (
        out,
        AiToolTraceEntry {
            tool: "get_mock_logs".to_string(),
            summary,
            success: true,
        },
    )
}

fn tool_validate_aura_spec(args: &serde_json::Value) -> (String, AiToolTraceEntry) {
    let Some(spec) = args.get("spec").and_then(|v| v.as_str()) else {
        return (
            "Missing required `spec` string argument.".to_string(),
            AiToolTraceEntry {
                tool: "validate_aura_spec".to_string(),
                summary: "Missing `spec` argument".to_string(),
                success: false,
            },
        );
    };
    match aura_parser::parse_request(spec) {
        Ok(req) => (
            format!(
                "Valid .aura spec: {} {} (name: '{}', {} headers, {} params, {} assertions, {} extractors).",
                req.method.as_str(),
                req.url,
                req.name,
                req.headers.len(),
                req.params.len(),
                req.scripts.assertions.len(),
                req.extractors.len()
            ),
            AiToolTraceEntry {
                tool: "validate_aura_spec".to_string(),
                summary: "Valid .aura spec".to_string(),
                success: true,
            },
        ),
        Err(e) => (
            format!("Invalid .aura spec: {e}"),
            AiToolTraceEntry {
                tool: "validate_aura_spec".to_string(),
                summary: "Invalid .aura spec".to_string(),
                success: false,
            },
        ),
    }
}

fn tool_validate_mock_toml(args: &serde_json::Value) -> (String, AiToolTraceEntry) {
    let Some(toml_str) = args.get("toml").and_then(|v| v.as_str()) else {
        return (
            "Missing required `toml` string argument.".to_string(),
            AiToolTraceEntry {
                tool: "validate_mock_toml".to_string(),
                summary: "Missing `toml` argument".to_string(),
                success: false,
            },
        );
    };
    match MockServerConfigFile::from_toml_str(toml_str) {
        Ok(cfg) => (
            format!(
                "Valid mock TOML: {} route(s), {} dataset(s).",
                cfg.routes.len(),
                cfg.datasets.len()
            ),
            AiToolTraceEntry {
                tool: "validate_mock_toml".to_string(),
                summary: format!("Valid mock TOML ({} routes)", cfg.routes.len()),
                success: true,
            },
        ),
        Err(e) => (
            format!("Invalid mock TOML: {e}"),
            AiToolTraceEntry {
                tool: "validate_mock_toml".to_string(),
                summary: "Invalid mock TOML".to_string(),
                success: false,
            },
        ),
    }
}

fn tool_validate_env_toml(args: &serde_json::Value) -> (String, AiToolTraceEntry) {
    let Some(toml_str) = args.get("toml").and_then(|v| v.as_str()) else {
        return (
            "Missing required `toml` string argument.".to_string(),
            AiToolTraceEntry {
                tool: "validate_env_toml".to_string(),
                summary: "Missing `toml` argument".to_string(),
                success: false,
            },
        );
    };
    match aura_sync::toml_to_environment(toml_str, None) {
        Ok(env) => (
            format!(
                "Valid environment TOML: '{}' ({} variable(s)).",
                env.name,
                env.variables.len()
            ),
            AiToolTraceEntry {
                tool: "validate_env_toml".to_string(),
                summary: format!("Valid env TOML '{}'", env.name),
                success: true,
            },
        ),
        Err(e) => (
            format!("Invalid environment TOML: {e}"),
            AiToolTraceEntry {
                tool: "validate_env_toml".to_string(),
                summary: "Invalid environment TOML".to_string(),
                success: false,
            },
        ),
    }
}

fn tool_generate_codegen(
    ctx: &AiReadOnlyContext,
    args: &serde_json::Value,
) -> (String, AiToolTraceEntry) {
    let Some(req) = &ctx.active_request else {
        return (
            "No active request to generate code for.".to_string(),
            AiToolTraceEntry {
                tool: "generate_codegen".to_string(),
                summary: "No active request".to_string(),
                success: false,
            },
        );
    };
    let lang_str = args
        .get("language")
        .and_then(|v| v.as_str())
        .unwrap_or("curl")
        .to_ascii_lowercase();
    let lang = match lang_str.as_str() {
        "fetch" | "js_fetch" | "javascript" => CodegenLanguage::JsFetch,
        "axios" | "js_axios" => CodegenLanguage::JsAxios,
        "python" | "python_requests" => CodegenLanguage::PythonRequests,
        "rust" | "rust_reqwest" => CodegenLanguage::RustReqwest,
        "go" | "go_http" => CodegenLanguage::GoHttp,
        "http" | "http_raw" | "raw" => CodegenLanguage::HttpRaw,
        _ => CodegenLanguage::Curl,
    };

    let mut tpl_ctx = TemplateContext::default();
    if let Some((_, env)) = ctx
        .environments
        .iter()
        .find(|(_, e)| ctx.active_env_id.as_deref() == Some(e.id.as_str()))
    {
        for v in &env.variables {
            if v.enabled {
                let val = if ctx.redact_secrets && (v.is_secret || is_sensitive_key(&v.key)) {
                    "[REDACTED]".to_string()
                } else {
                    v.value.clone()
                };
                tpl_ctx.environment_vars.insert(v.key.clone(), val);
            }
        }
    }

    let snippet = generate_snippet(req, Some(&tpl_ctx), lang);
    (
        format!("### Codegen ({})\n```\n{}\n```", lang.label(), snippet),
        AiToolTraceEntry {
            tool: "generate_codegen".to_string(),
            summary: format!("Generated {} snippet", lang.label()),
            success: true,
        },
    )
}

fn tool_list_cookies(ctx: &AiReadOnlyContext) -> (String, AiToolTraceEntry) {
    if ctx.cookies.is_empty() {
        return (
            "Cookie jar is empty.".to_string(),
            AiToolTraceEntry {
                tool: "list_cookies".to_string(),
                summary: "0 cookies".to_string(),
                success: true,
            },
        );
    }
    let mut out = format!("### Cookie Jar ({} entries)\n", ctx.cookies.len());
    for c in &ctx.cookies {
        let val = if ctx.redact_secrets {
            "[REDACTED]"
        } else {
            c.value.as_str()
        };
        out.push_str(&format!(
            "- `{}` = `{}` (domain: {}, path: {}, secure: {}, httpOnly: {})\n",
            c.name, val, c.domain, c.path, c.secure, c.http_only
        ));
    }
    let summary = format!("Listed {} cookie(s)", ctx.cookies.len());
    (
        out,
        AiToolTraceEntry {
            tool: "list_cookies".to_string(),
            summary,
            success: true,
        },
    )
}

fn tool_get_git_status(ctx: &AiReadOnlyContext) -> (String, AiToolTraceEntry) {
    let Some(root) = ctx
        .workspace_root
        .as_ref()
        .or_else(|| ctx.collection_roots.first().map(|(_, p)| p))
    else {
        return (
            "No workspace or collection root open.".to_string(),
            AiToolTraceEntry {
                tool: "get_git_status".to_string(),
                summary: "No workspace open".to_string(),
                success: false,
            },
        );
    };
    match aura_sync::git_status(root) {
        Ok(snap) => {
            let total_changes = snap.staged.len() + snap.unstaged.len();
            let mut out = format!(
                "### Git Status (branch: `{}`)\n- Clean: {}\n- Staged: {}, Unstaged: {}\n",
                snap.branch,
                total_changes == 0,
                snap.staged.len(),
                snap.unstaged.len()
            );
            for e in snap.staged.iter().take(25) {
                out.push_str(&format!("  - [staged {:?}] {}\n", e.kind, e.path));
            }
            for e in snap.unstaged.iter().take(25) {
                out.push_str(&format!("  - [unstaged {:?}] {}\n", e.kind, e.path));
            }
            let summary = format!("Git status on '{}' ({total_changes} changes)", snap.branch);
            (
                out,
                AiToolTraceEntry {
                    tool: "get_git_status".to_string(),
                    summary,
                    success: true,
                },
            )
        }
        Err(e) => (
            format!("Git status failed: {e}"),
            AiToolTraceEntry {
                tool: "get_git_status".to_string(),
                summary: "Git status failed".to_string(),
                success: false,
            },
        ),
    }
}

fn tool_get_git_diff(
    ctx: &AiReadOnlyContext,
    args: &serde_json::Value,
) -> (String, AiToolTraceEntry) {
    let Some(root) = ctx
        .workspace_root
        .as_ref()
        .or_else(|| ctx.collection_roots.first().map(|(_, p)| p))
    else {
        return (
            "No workspace or collection root open.".to_string(),
            AiToolTraceEntry {
                tool: "get_git_diff".to_string(),
                summary: "No workspace open".to_string(),
                success: false,
            },
        );
    };
    let path = args.get("path").and_then(|v| v.as_str()).unwrap_or("");
    let staged = args.get("staged").and_then(|v| v.as_bool()).unwrap_or(false);
    match aura_sync::git_diff(root, path, staged) {
        Ok(diff) => (
            format!("### Git Diff (`{path}`)\n```diff\n{diff}\n```"),
            AiToolTraceEntry {
                tool: "get_git_diff".to_string(),
                summary: format!("Read git diff for '{path}'"),
                success: true,
            },
        ),
        Err(e) => (
            format!("Git diff failed: {e}"),
            AiToolTraceEntry {
                tool: "get_git_diff".to_string(),
                summary: "Git diff failed".to_string(),
                success: false,
            },
        ),
    }
}

fn tool_list_load_profiles(ctx: &AiReadOnlyContext) -> (String, AiToolTraceEntry) {
    if ctx.load_profiles.is_empty() {
        return (
            "No saved load test profiles in workspace.".to_string(),
            AiToolTraceEntry {
                tool: "list_load_profiles".to_string(),
                summary: "0 load profiles".to_string(),
                success: true,
            },
        );
    }
    let out = format!(
        "### Load Test Profiles\n{}",
        ctx.load_profiles
            .iter()
            .map(|p| format!("- {p}"))
            .collect::<Vec<_>>()
            .join("\n")
    );
    let summary = format!("Listed {} load profile(s)", ctx.load_profiles.len());
    (
        out,
        AiToolTraceEntry {
            tool: "list_load_profiles".to_string(),
            summary,
            success: true,
        },
    )
}

fn tool_list_commands(ctx: &AiReadOnlyContext) -> (String, AiToolTraceEntry) {
    let mut map: BTreeMap<&str, &str> = BTreeMap::new();
    for (id, label) in &ctx.available_commands {
        map.insert(id.as_str(), label.as_str());
    }
    let out = map
        .into_iter()
        .map(|(id, label)| format!("- `{id}`: {label}"))
        .collect::<Vec<_>>()
        .join("\n");
    (
        format!("### Available Aura Commands\n{out}"),
        AiToolTraceEntry {
            tool: "list_commands".to_string(),
            summary: format!("Listed {} command(s)", ctx.available_commands.len()),
            success: true,
        },
    )
}
