//! URL `:name` path template parsing, synchronization, and substitution helpers.

use crate::model::ParamItem;
use crate::templating::TemplateContext;
use std::collections::{HashMap, HashSet};

/// Splits `url` into `(prefix_before_path, path, suffix_from_query_or_fragment)`.
///
/// The path starts at the first `/` after any URL scheme (`://` or `//`) or authority.
/// If there is no `/` before `?` or `#`, `path` is empty.
fn split_url_path(url: &str) -> (&str, &str, &str) {
    let suffix_start = url.find(['?', '#']).unwrap_or(url.len());
    let before_suffix = &url[..suffix_start];
    let suffix = &url[suffix_start..];

    let authority_search_start = if let Some(scheme_pos) = before_suffix.find("://") {
        scheme_pos + 3
    } else if before_suffix.starts_with("//") {
        2
    } else {
        0
    };

    if let Some(rel_slash) = before_suffix[authority_search_start..].find('/') {
        let path_start = authority_search_start + rel_slash;
        (&before_suffix[..path_start], &before_suffix[path_start..], suffix)
    } else {
        (before_suffix, "", suffix)
    }
}

/// Returns `true` if `name` is a valid `:name` path parameter identifier
/// (`[a-zA-Z_][a-zA-Z0-9_-]*`).
pub fn is_valid_path_param_name(name: &str) -> bool {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !(first.is_ascii_alphabetic() || first == '_') {
        return false;
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// Parses a `:name` segment, returning `Some(name)` if valid.
fn parse_param_segment(segment: &str) -> Option<&str> {
    let name = segment.strip_prefix(':')?;
    if is_valid_path_param_name(name) {
        Some(name)
    } else {
        None
    }
}

/// Extracts unique `:name` path parameter names from `url` in order of first appearance.
///
/// Only inspects the URL path (after authority, before `?` or `#`), so ports like `:8080`
/// or `localhost:/...` authority colons are never treated as path parameters.
pub fn extract_path_param_names(url: &str) -> Vec<String> {
    let (_prefix, path, _suffix) = split_url_path(url);
    if path.is_empty() {
        return Vec::new();
    }

    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for seg in path.split('/') {
        if let Some(name) = parse_param_segment(seg) {
            if seen.insert(name) {
                out.push(name.to_string());
            }
        }
    }
    out
}

/// Percent-encodes a single URL path segment per RFC 3986 unreserved characters
/// (`A-Z`, `a-z`, `0-9`, `-`, `.`, `_`, `~`).
pub fn encode_path_segment(value: &str) -> String {
    let mut encoded = String::with_capacity(value.len());
    for byte in value.as_bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                encoded.push(*byte as char);
            }
            b => {
                encoded.push('%');
                encoded.push(hex_upper(b >> 4));
                encoded.push(hex_upper(b & 0x0F));
            }
        }
    }
    encoded
}

fn hex_upper(nibble: u8) -> char {
    match nibble {
        0..=9 => (b'0' + nibble) as char,
        10..=15 => (b'A' + (nibble - 10)) as char,
        _ => unreachable!(),
    }
}

/// Substitutes enabled `:name` path parameters in `url`.
///
/// - Each enabled `ParamItem` has its value resolved through `ctx` (if provided) and
///   percent-encoded as a URL path segment.
/// - Disabled parameters or `:name` tokens without an enabled entry are left literal.
/// - Enabled parameters with an empty value substitute `""`.
pub fn substitute_path_params(
    url: &str,
    path_params: &[ParamItem],
    ctx: Option<&TemplateContext>,
) -> String {
    if path_params.is_empty() {
        return url.to_string();
    }

    let mut values: HashMap<&str, String> = HashMap::new();
    for p in path_params {
        if p.enabled && !p.key.is_empty() {
            let rendered = match ctx {
                Some(c) => c.render(&p.value),
                None => p.value.clone(),
            };
            values.insert(p.key.as_str(), encode_path_segment(&rendered));
        }
    }

    if values.is_empty() {
        return url.to_string();
    }

    let (prefix, path, suffix) = split_url_path(url);
    if path.is_empty() {
        return url.to_string();
    }

    let new_path: Vec<String> = path
        .split('/')
        .map(|seg| {
            if let Some(name) = parse_param_segment(seg) {
                if let Some(val) = values.get(name) {
                    return val.clone();
                }
            }
            seg.to_string()
        })
        .collect();

    format!("{prefix}{}{suffix}", new_path.join("/"))
}

/// Renames `:old_name` segments in the URL path to `:new_name`.
pub fn rename_path_param_in_url(url: &str, old_name: &str, new_name: &str) -> String {
    if old_name.is_empty() || new_name.is_empty() || old_name == new_name {
        return url.to_string();
    }
    let (prefix, path, suffix) = split_url_path(url);
    if path.is_empty() {
        return url.to_string();
    }

    let new_path: Vec<String> = path
        .split('/')
        .map(|seg| {
            if parse_param_segment(seg) == Some(old_name) {
                format!(":{new_name}")
            } else {
                seg.to_string()
            }
        })
        .collect();

    format!("{prefix}{}{suffix}", new_path.join("/"))
}

/// Removes `/:name` segments from the URL path.
pub fn remove_path_param_from_url(url: &str, name: &str) -> String {
    if name.is_empty() {
        return url.to_string();
    }
    let (prefix, path, suffix) = split_url_path(url);
    if path.is_empty() {
        return url.to_string();
    }

    let mut new_segs: Vec<&str> = Vec::new();
    for (idx, seg) in path.split('/').enumerate() {
        if idx > 0 && parse_param_segment(seg) == Some(name) {
            continue;
        }
        new_segs.push(seg);
    }

    let joined = new_segs.join("/");
    let normalized_path = if joined.is_empty() && !path.is_empty() {
        "/".to_string()
    } else {
        joined
    };
    format!("{prefix}{normalized_path}{suffix}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_path_params_ignoring_ports_and_query() {
        assert_eq!(
            extract_path_param_names("http://localhost:8080/api/users/:user_id/posts/:post-id?tab=1#top"),
            vec!["user_id", "post-id"]
        );
        assert_eq!(
            extract_path_param_names("localhost:/api/download/:id"),
            vec!["id"]
        );
        assert_eq!(
            extract_path_param_names("{{base_url}}/api/:id/items/:id"),
            vec!["id"]
        );
        assert_eq!(
            extract_path_param_names("http://localhost:3000/api/:123/:/:valid"),
            vec!["valid"]
        );
    }

    #[test]
    fn substitutes_enabled_and_encodes_segments() {
        let mut ctx = TemplateContext::new();
        ctx.environment_vars
            .insert("env_id".to_string(), "hello world/1".to_string());
        let params = vec![
            ParamItem::new("id", "{{env_id}}"),
            ParamItem {
                key: "disabled".into(),
                value: "ignored".into(),
                enabled: false,
                description: None,
            },
            ParamItem::new("empty", ""),
        ];

        let out = substitute_path_params(
            "http://localhost:8080/api/:id/:disabled/:empty?a=1",
            &params,
            Some(&ctx),
        );
        assert_eq!(
            out,
            "http://localhost:8080/api/hello%20world%2F1/:disabled/?a=1"
        );
    }

    #[test]
    fn rename_and_remove_path_param_in_url() {
        let url = "http://localhost:8080/api/download/:id?fmt=zip";
        assert_eq!(
            rename_path_param_in_url(url, "id", "file_id"),
            "http://localhost:8080/api/download/:file_id?fmt=zip"
        );
        assert_eq!(
            remove_path_param_from_url(url, "id"),
            "http://localhost:8080/api/download?fmt=zip"
        );
    }
}
