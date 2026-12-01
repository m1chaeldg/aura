//! cURL command parser into `AuraRequest`.
//!
//! Supports bash, Chrome/Firefox Copy-as-cURL (`$'...'` ANSI-C quoting),
//! PowerShell (`` ` ``) and Windows CMD (`^`) line continuations,
//! `-X`/`--request`, `-H`/`--header`, `-d`/`--data*`/`--data-urlencode`,
//! `-F`/`--form`, `-G`/`--get`, `-u`/`--user`, `--oauth2-bearer`,
//! `-A`/`--user-agent`, `-b`/`--cookie`, `-e`/`--referer`, `--url`,
//! `-k`/`--insecure`, `-L`/`--location`, `-m`/`--max-time`, and `--compressed`.

use anyhow::{anyhow, Result};
use aura_core::model::{
    AuraRequest, AuthConfig, BodyType, HeaderItem, HttpMethod, MultipartPart, ParamItem,
};
use url::Url;

/// Parse a raw cURL command into an `AuraRequest`.
pub fn parse_curl_command(curl_str: &str) -> Result<AuraRequest> {
    let normalized = normalize_line_continuations(curl_str);
    let clean = normalized.trim();
    if !clean.to_ascii_lowercase().starts_with("curl") {
        return Err(anyhow!("Not a valid cURL command (must start with curl)"));
    }

    let tokens = tokenize(clean);
    if tokens.is_empty() {
        return Err(anyhow!("Empty cURL command"));
    }

    let mut method: Option<HttpMethod> = None;
    let mut url_str = String::new();
    let mut headers: Vec<HeaderItem> = Vec::new();
    let mut data_parts: Vec<(String, bool)> = Vec::new(); // (value, is_urlencode)
    let mut form_parts: Vec<MultipartPart> = Vec::new();
    let mut force_get = false;
    let mut basic_auth: Option<String> = None;
    let mut bearer_token: Option<String> = None;
    let mut verify_ssl: Option<bool> = None;
    let mut follow_redirects: Option<bool> = None;
    let mut timeout_ms: Option<u64> = None;

    let mut i = 1;
    while i < tokens.len() {
        let token = tokens[i].as_str();

        // Support `--flag=value` syntax
        let (flag, inline_val) = if token.starts_with("--") {
            if let Some((f, v)) = token.split_once('=') {
                (f, Some(v))
            } else {
                (token, None)
            }
        } else {
            (token, None)
        };

        let next_val = |idx: &mut usize| -> Option<String> {
            if let Some(v) = inline_val {
                *idx += 1;
                Some(v.to_string())
            } else if *idx + 1 < tokens.len() {
                let v = tokens[*idx + 1].clone();
                *idx += 2;
                Some(v)
            } else {
                *idx += 1;
                None
            }
        };

        match flag {
            "-X" | "--request" => {
                if let Some(m_str) = next_val(&mut i) {
                    method = Some(parse_http_method(&m_str));
                }
            }
            "-H" | "--header" => {
                if let Some(h_val) = next_val(&mut i) {
                    if let Some((k, v)) = h_val.split_once(':') {
                        let key = k.trim();
                        let val = v.trim();
                        if key.eq_ignore_ascii_case("authorization") {
                            if let Some(tok) = val
                                .strip_prefix("Bearer ")
                                .or_else(|| val.strip_prefix("bearer "))
                            {
                                bearer_token = Some(tok.trim().to_string());
                                continue;
                            }
                        }
                        headers.push(HeaderItem {
                            key: key.to_string(),
                            value: val.to_string(),
                            enabled: true,
                            description: None,
                        });
                    }
                }
            }
            "-d" | "--data" | "--data-raw" | "--data-binary" | "--data-ascii" => {
                if let Some(d) = next_val(&mut i) {
                    data_parts.push((d, false));
                }
            }
            "--data-urlencode" => {
                if let Some(d) = next_val(&mut i) {
                    data_parts.push((d, true));
                }
            }
            "-F" | "--form" | "--form-string" => {
                if let Some(f) = next_val(&mut i) {
                    let is_string_only = flag == "--form-string";
                    if let Some(part) = parse_form_part(&f, is_string_only) {
                        form_parts.push(part);
                    }
                }
            }
            "-G" | "--get" => {
                force_get = true;
                i += 1;
            }
            "-u" | "--user" => {
                if let Some(u) = next_val(&mut i) {
                    basic_auth = Some(u);
                }
            }
            "--oauth2-bearer" => {
                if let Some(tok) = next_val(&mut i) {
                    bearer_token = Some(tok);
                }
            }
            "-A" | "--user-agent" => {
                if let Some(ua) = next_val(&mut i) {
                    headers.push(HeaderItem::new("User-Agent", ua));
                }
            }
            "-b" | "--cookie" => {
                if let Some(cookie) = next_val(&mut i) {
                    headers.push(HeaderItem::new("Cookie", cookie));
                }
            }
            "-e" | "--referer" => {
                if let Some(referer) = next_val(&mut i) {
                    headers.push(HeaderItem::new("Referer", referer));
                }
            }
            "--url" => {
                if let Some(u) = next_val(&mut i) {
                    url_str = u;
                }
            }
            "-k" | "--insecure" => {
                verify_ssl = Some(false);
                i += 1;
            }
            "-L" | "--location" => {
                follow_redirects = Some(true);
                i += 1;
            }
            "-m" | "--max-time" => {
                if let Some(secs_str) = next_val(&mut i) {
                    if let Ok(secs) = secs_str.parse::<f64>() {
                        if secs >= 0.0 {
                            timeout_ms = Some((secs * 1000.0) as u64);
                        }
                    }
                }
            }
            "--compressed" | "-s" | "--silent" | "-S" | "--show-error" | "-v" | "--verbose"
            | "-i" | "--include" | "-I" | "--head" => {
                if flag == "-I" || flag == "--head" {
                    method = Some(HttpMethod::HEAD);
                }
                i += 1;
            }
            _ => {
                if !token.starts_with('-')
                    && (token.starts_with("http://") || token.starts_with("https://"))
                {
                    url_str = token.to_string();
                }
                i += 1;
            }
        }
    }

    if url_str.is_empty() {
        for token in &tokens[1..] {
            if !token.starts_with('-') && (token.contains("://") || token.contains('.')) {
                url_str = token.clone();
                break;
            }
        }
    }

    if url_str.is_empty() {
        return Err(anyhow!("Could not find target URL in cURL command"));
    }

    // Resolve final HTTP method
    let final_method = if force_get {
        HttpMethod::GET
    } else if let Some(m) = method {
        m
    } else if !data_parts.is_empty() || !form_parts.is_empty() {
        HttpMethod::POST
    } else {
        HttpMethod::GET
    };

    let mut params = Vec::new();
    if let Ok(parsed_url) = Url::parse(&url_str) {
        for (k, v) in parsed_url.query_pairs() {
            params.push(ParamItem {
                key: k.to_string(),
                value: v.to_string(),
                enabled: true,
                description: None,
            });
        }
    }

    let content_type_header = headers
        .iter()
        .find(|h| h.key.eq_ignore_ascii_case("content-type"))
        .map(|h| h.value.to_lowercase())
        .unwrap_or_default();

    let body = if force_get {
        // `-G` moves `-d` / `--data-urlencode` pairs into query params
        for (raw, _) in data_parts {
            for pair in raw.split('&') {
                if let Some((k, v)) = pair.split_once('=') {
                    params.push(ParamItem::new(k, v));
                } else if !pair.is_empty() {
                    params.push(ParamItem::new(pair, ""));
                }
            }
        }
        BodyType::None
    } else if !form_parts.is_empty() {
        BodyType::Multipart(form_parts)
    } else if !data_parts.is_empty() {
        let has_urlencode = data_parts.iter().any(|(_, is_enc)| *is_enc);
        let joined = data_parts
            .iter()
            .map(|(s, _)| s.as_str())
            .collect::<Vec<_>>()
            .join("&");

        if has_urlencode || content_type_header.contains("application/x-www-form-urlencoded") {
            let items = joined
                .split('&')
                .filter(|s| !s.is_empty())
                .map(|pair| {
                    if let Some((k, v)) = pair.split_once('=') {
                        ParamItem::new(k, v)
                    } else {
                        ParamItem::new(pair, "")
                    }
                })
                .collect();
            BodyType::FormUrlEncoded(items)
        } else if content_type_header.contains("application/json")
            || joined.trim_start().starts_with('{')
            || joined.trim_start().starts_with('[')
        {
            BodyType::Json(joined)
        } else if content_type_header.contains("xml") || joined.trim_start().starts_with('<') {
            BodyType::Xml(joined)
        } else {
            BodyType::Text(joined)
        }
    } else {
        BodyType::None
    };

    let req_name = derive_curl_request_name(final_method, &url_str);
    let mut req = AuraRequest::new(req_name, final_method, url_str);
    req.params = params;
    req.headers = headers;
    req.body = body;
    req.settings.verify_ssl = verify_ssl;
    req.settings.follow_redirects = follow_redirects;
    req.settings.timeout_ms = timeout_ms;

    if let Some(tok) = bearer_token {
        req.auth = AuthConfig::Bearer { token: tok };
        req.settings.inherit_auth = false;
    } else if let Some(auth_val) = basic_auth {
        if let Some((user, pass)) = auth_val.split_once(':') {
            req.auth = AuthConfig::Basic {
                username: user.to_string(),
                password: pass.to_string(),
            };
        } else {
            req.auth = AuthConfig::Basic {
                username: auth_val,
                password: String::new(),
            };
        }
        req.settings.inherit_auth = false;
    }

    Ok(req)
}

fn derive_curl_request_name(method: HttpMethod, url_str: &str) -> String {
    if let Ok(parsed) = Url::parse(url_str) {
        let path = parsed.path().trim_end_matches('/');
        if !path.is_empty() && path != "/" {
            return format!("{} {}", method.as_str(), path);
        }
        if let Some(host) = parsed.host_str() {
            return format!("{} {}", method.as_str(), host);
        }
    }
    "cURL Request".to_string()
}

fn parse_http_method(m: &str) -> HttpMethod {
    match m.to_uppercase().as_str() {
        "POST" => HttpMethod::POST,
        "PUT" => HttpMethod::PUT,
        "PATCH" => HttpMethod::PATCH,
        "DELETE" => HttpMethod::DELETE,
        "HEAD" => HttpMethod::HEAD,
        "OPTIONS" => HttpMethod::OPTIONS,
        _ => HttpMethod::GET,
    }
}

fn parse_form_part(raw: &str, string_only: bool) -> Option<MultipartPart> {
    let (name, rest) = raw.split_once('=')?;
    let name = name.trim().to_string();

    // Optional `;type=mime/type` suffix
    let (val_part, content_type) = if let Some((v, ct)) = rest.split_once(";type=") {
        (v, Some(ct.trim().to_string()))
    } else {
        (rest, None)
    };

    if !string_only && val_part.starts_with('@') {
        let file_path = val_part[1..].trim().to_string();
        Some(MultipartPart {
            name,
            value: None,
            file_path: Some(file_path),
            content_type,
        })
    } else {
        Some(MultipartPart {
            name,
            value: Some(val_part.to_string()),
            file_path: None,
            content_type,
        })
    }
}

/// Removes bash (`\`), PowerShell (`` ` ``), and Windows CMD (`^`) line continuations.
fn normalize_line_continuations(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let chars: Vec<char> = input.chars().collect();
    let len = chars.len();
    let mut i = 0;

    while i < len {
        let ch = chars[i];
        if ch == '\\' || ch == '`' || ch == '^' {
            if i + 1 < len && chars[i + 1] == '\n' {
                out.push(' ');
                i += 2;
                continue;
            }
            if i + 2 < len && chars[i + 1] == '\r' && chars[i + 2] == '\n' {
                out.push(' ');
                i += 3;
                continue;
            }
        }
        out.push(ch);
        i += 1;
    }

    out
}

/// Shell-like tokenizer supporting `'...'`, `"..."`, and `$'...'` (ANSI-C quoting).
fn tokenize(input: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut in_single_quote = false;
    let mut in_double_quote = false;
    let mut in_ansi_c_quote = false;

    let chars: Vec<char> = input.chars().collect();
    let len = chars.len();
    let mut i = 0;

    while i < len {
        let ch = chars[i];

        if in_ansi_c_quote {
            if ch == '\\' && i + 1 < len {
                let next = chars[i + 1];
                match next {
                    'n' => current.push('\n'),
                    'r' => current.push('\r'),
                    't' => current.push('\t'),
                    '\\' => current.push('\\'),
                    '\'' => current.push('\''),
                    '"' => current.push('"'),
                    'x' if i + 3 < len => {
                        let hex: String = chars[i + 2..i + 4].iter().collect();
                        if let Ok(byte) = u8::from_str_radix(&hex, 16) {
                            current.push(byte as char);
                            i += 4;
                            continue;
                        }
                        current.push(next);
                    }
                    other => current.push(other),
                }
                i += 2;
                continue;
            }
            if ch == '\'' {
                in_ansi_c_quote = false;
                i += 1;
                continue;
            }
            current.push(ch);
            i += 1;
            continue;
        }

        if in_single_quote {
            if ch == '\'' {
                in_single_quote = false;
            } else {
                current.push(ch);
            }
            i += 1;
            continue;
        }

        if in_double_quote {
            if ch == '\\' && i + 1 < len {
                let next = chars[i + 1];
                if matches!(next, '"' | '\\' | '$' | '`') {
                    current.push(next);
                    i += 2;
                    continue;
                }
            }
            if ch == '"' {
                in_double_quote = false;
            } else {
                current.push(ch);
            }
            i += 1;
            continue;
        }

        // Unquoted context
        if ch == '$' && i + 1 < len && chars[i + 1] == '\'' {
            in_ansi_c_quote = true;
            i += 2;
            continue;
        }
        if ch == '\\' && i + 1 < len {
            current.push(chars[i + 1]);
            i += 2;
            continue;
        }
        if ch == '\'' {
            in_single_quote = true;
            i += 1;
            continue;
        }
        if ch == '"' {
            in_double_quote = true;
            i += 1;
            continue;
        }
        if ch.is_whitespace() {
            if !current.is_empty() {
                tokens.push(std::mem::take(&mut current));
            }
            i += 1;
            continue;
        }

        current.push(ch);
        i += 1;
    }

    if !current.is_empty() {
        tokens.push(current);
    }

    tokens
}
