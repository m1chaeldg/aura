//! Pure domain models, route/request rule matching, template rendering, and collection
//! conversion for Aura's local & production Mock Server.

use crate::model::AuraRequest;
use crate::templating::TemplateContext;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use url::Url;

pub const DEFAULT_MAX_BODY_BYTES: usize = 10 * 1024 * 1024; // 10 MiB

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "snake_case")]
pub enum MockPathMatcher {
    Exact(String),
    /// Supports `:param` / `{param}` segments and `*` / `**` wildcards.
    Pattern(String),
    Regex(String),
}

impl Default for MockPathMatcher {
    fn default() -> Self {
        Self::Exact("/".to_string())
    }
}

impl MockPathMatcher {
    fn specificity(&self) -> u8 {
        match self {
            Self::Exact(_) => 3,
            Self::Pattern(_) => 2,
            Self::Regex(_) => 1,
        }
    }

    pub fn display_value(&self) -> &str {
        match self {
            Self::Exact(s) | Self::Pattern(s) | Self::Regex(s) => s.as_str(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MatchOperator {
    #[default]
    Equals,
    NotEquals,
    Contains,
    NotContains,
    StartsWith,
    EndsWith,
    Regex,
    Exists,
    NotExists,
    Gt,
    Gte,
    Lt,
    Lte,
}

impl MatchOperator {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Equals => "equals",
            Self::NotEquals => "not equals",
            Self::Contains => "contains",
            Self::NotContains => "not contains",
            Self::StartsWith => "starts with",
            Self::EndsWith => "ends with",
            Self::Regex => "matches regex",
            Self::Exists => "exists",
            Self::NotExists => "does not exist",
            Self::Gt => ">",
            Self::Gte => ">=",
            Self::Lt => "<",
            Self::Lte => "<=",
        }
    }

    pub fn all() -> &'static [Self] {
        &[
            Self::Equals,
            Self::NotEquals,
            Self::Contains,
            Self::NotContains,
            Self::StartsWith,
            Self::EndsWith,
            Self::Regex,
            Self::Exists,
            Self::NotExists,
            Self::Gt,
            Self::Gte,
            Self::Lt,
            Self::Lte,
        ]
    }

    pub fn needs_value(&self) -> bool {
        !matches!(self, Self::Exists | Self::NotExists)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConditionCombinator {
    #[default]
    All,
    Any,
}

impl ConditionCombinator {
    pub fn label(&self) -> &'static str {
        match self {
            Self::All => "ALL (AND)",
            Self::Any => "ANY (OR)",
        }
    }

    pub fn all() -> &'static [Self] {
        &[Self::All, Self::Any]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConditionTarget {
    #[default]
    Header,
    Query,
    BodyJsonPath,
    BodyText,
    RouteParam,
    Cookie,
    Method,
    Path,
    ClientIp,
}

impl ConditionTarget {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Header => "Header",
            Self::Query => "Query Param",
            Self::BodyJsonPath => "Body JSONPath",
            Self::BodyText => "Body Text",
            Self::RouteParam => "Route Param",
            Self::Cookie => "Cookie",
            Self::Method => "Method",
            Self::Path => "Path",
            Self::ClientIp => "Client IP",
        }
    }

    pub fn all() -> &'static [Self] {
        &[
            Self::Header,
            Self::Query,
            Self::BodyJsonPath,
            Self::BodyText,
            Self::RouteParam,
            Self::Cookie,
            Self::Method,
            Self::Path,
            Self::ClientIp,
        ]
    }

    pub fn needs_property(&self) -> bool {
        matches!(
            self,
            Self::Header | Self::Query | Self::BodyJsonPath | Self::RouteParam | Self::Cookie
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct MockCondition {
    #[serde(default)]
    pub target: ConditionTarget,
    #[serde(default)]
    pub property: String,
    #[serde(default)]
    pub operator: MatchOperator,
    #[serde(default)]
    pub value: String,
    #[serde(default)]
    pub case_sensitive: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum MockConditionNode {
    Leaf(MockCondition),
    Group(MockConditionGroup),
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct MockConditionGroup {
    #[serde(default)]
    pub combinator: ConditionCombinator,
    #[serde(default)]
    pub negate: bool,
    #[serde(default)]
    pub conditions: Vec<MockConditionNode>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MockHeaderMatcher {
    pub name: String,
    #[serde(default)]
    pub operator: MatchOperator,
    #[serde(default)]
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MockQueryMatcher {
    pub name: String,
    #[serde(default)]
    pub operator: MatchOperator,
    #[serde(default)]
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum MockBodyMatcher {
    Exact {
        value: String,
    },
    Contains {
        value: String,
    },
    Regex {
        pattern: String,
    },
    JsonPath {
        path: String,
        #[serde(default)]
        operator: MatchOperator,
        #[serde(default)]
        value: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct MockRequestRule {
    /// Empty or `["*"]` matches any HTTP method.
    #[serde(default)]
    pub methods: Vec<String>,
    #[serde(default)]
    pub path: MockPathMatcher,
    #[serde(default)]
    pub query: Vec<MockQueryMatcher>,
    #[serde(default)]
    pub headers: Vec<MockHeaderMatcher>,
    #[serde(default)]
    pub body: Option<MockBodyMatcher>,
    /// Outlook-style nested WHEN condition group (`ALL` / `ANY` / `NOT`).
    #[serde(default)]
    pub when: Option<MockConditionGroup>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MockResponseMode {
    #[default]
    Static,
    Template,
    Dataset,
    Script,
    File,
}

impl MockResponseMode {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Static => "Static",
            Self::Template => "Template / Faker",
            Self::Dataset => "User Dataset / CRUD",
            Self::Script => "JS Script (deno_core)",
            Self::File => "File / Binary",
        }
    }

    pub fn all() -> &'static [Self] {
        &[
            Self::Static,
            Self::Template,
            Self::Dataset,
            Self::Script,
            Self::File,
        ]
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MockResponseSpec {
    #[serde(default)]
    pub mode: MockResponseMode,
    #[serde(default = "default_status")]
    pub status: u16,
    #[serde(default)]
    pub headers: HashMap<String, String>,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub script: String,
    #[serde(default)]
    pub dataset_name: Option<String>,
    #[serde(default)]
    pub file_path: Option<String>,
    #[serde(default)]
    pub delay_ms: Option<u64>,
}

fn default_status() -> u16 {
    200
}

impl Default for MockResponseSpec {
    fn default() -> Self {
        Self {
            mode: MockResponseMode::Static,
            status: 200,
            headers: HashMap::new(),
            body: "{\"ok\": true}".to_string(),
            script: String::new(),
            dataset_name: None,
            file_path: None,
            delay_ms: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MockRouteRule {
    pub id: String,
    pub name: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub priority: i32,
    /// Outlook-style flow control: when `true` (default), stop evaluating further rules after matching.
    /// When `false`, apply response headers/delay and continue to subsequent rules.
    #[serde(default = "default_true")]
    pub stop_processing: bool,
    pub rule: MockRequestRule,
    pub response: MockResponseSpec,
}

fn default_true() -> bool {
    true
}

impl MockRouteRule {
    pub fn simple(
        method: impl Into<String>,
        path: impl Into<String>,
        status: u16,
        body: impl Into<String>,
    ) -> Self {
        let m = method.into();
        let p = path.into();
        let path_matcher = if p.contains(':') || p.contains('{') || p.contains('*') {
            MockPathMatcher::Pattern(p.clone())
        } else {
            MockPathMatcher::Exact(p.clone())
        };
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name: format!("{} {}", m.to_uppercase(), p),
            enabled: true,
            priority: 0,
            stop_processing: true,
            rule: MockRequestRule {
                methods: vec![m],
                path: path_matcher,
                ..Default::default()
            },
            response: MockResponseSpec {
                status,
                body: body.into(),
                ..Default::default()
            },
        }
    }

    /// Sample rule that mirrors Postman Echo by returning a JSON envelope containing
    /// URL, method, path, query args, route params, headers, parsed auth metadata, and body.
    pub fn sample_postman_echo() -> Self {
        let script = r#"const headers = req.headers || {};
const findHeader = (name) => {
  const lower = name.toLowerCase();
  for (const k of Object.keys(headers)) {
    if (k.toLowerCase() === lower) return headers[k];
  }
  return null;
};

const host = findHeader("host") || "localhost";
const proto = findHeader("x-forwarded-proto") || "http";
const url = `${proto}://${host}${req.rawPath || req.path}`;

const rawAuth = findHeader("authorization");
let auth = null;
if (rawAuth) {
  const spaceIdx = rawAuth.indexOf(" ");
  const scheme = spaceIdx > 0 ? rawAuth.slice(0, spaceIdx) : rawAuth;
  auth = { scheme, present: true };
}

let parsedJson = null;
if (req.body && req.body.trim().length > 0) {
  try {
    parsedJson = req.json();
  } catch (_) {
    parsedJson = null;
  }
}

respond({
  status: 200,
  headers: { "Content-Type": "application/json" },
  body: {
    url,
    method: req.method,
    path: req.path,
    args: req.query || {},
    params: req.params || {},
    headers,
    auth,
    data: req.body || "",
    json: parsedJson,
    clientIp: req.clientIp || null
  }
});"#;

        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name: "Sample: Postman Echo".to_string(),
            enabled: true,
            priority: 0,
            stop_processing: true,
            rule: MockRequestRule {
                methods: Vec::new(),
                path: MockPathMatcher::Pattern("/echo/**".to_string()),
                when: Some(MockConditionGroup {
                    combinator: ConditionCombinator::All,
                    negate: false,
                    conditions: Vec::new(),
                }),
                ..Default::default()
            },
            response: MockResponseSpec {
                mode: MockResponseMode::Script,
                status: 200,
                headers: HashMap::from([("Content-Type".to_string(), "application/json".to_string())]),
                script: script.to_string(),
                ..Default::default()
            },
        }
    }

    /// Sample rule that echoes back only the incoming request body as-is,
    /// preserving the incoming `Content-Type` header when present.
    pub fn sample_standard_echo() -> Self {
        let script = r#"const headers = req.headers || {};
let contentType = "text/plain; charset=utf-8";
for (const k of Object.keys(headers)) {
  if (k.toLowerCase() === "content-type" && headers[k]) {
    contentType = headers[k];
    break;
  }
}

respond({
  status: 200,
  headers: { "Content-Type": contentType },
  body: req.body || ""
});"#;

        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name: "Sample: Standard Echo".to_string(),
            enabled: true,
            priority: 0,
            stop_processing: true,
            rule: MockRequestRule {
                methods: Vec::new(),
                path: MockPathMatcher::Pattern("/echo-body/**".to_string()),
                when: Some(MockConditionGroup {
                    combinator: ConditionCombinator::All,
                    negate: false,
                    conditions: Vec::new(),
                }),
                ..Default::default()
            },
            response: MockResponseSpec {
                mode: MockResponseMode::Script,
                status: 200,
                headers: HashMap::from([("Content-Type".to_string(), "text/plain".to_string())]),
                script: script.to_string(),
                ..Default::default()
            },
        }
    }

    /// Sample rule demonstrating `Template / Faker` mode for echoing request context
    /// (`{{req.method}}`, `{{req.path}}`, `{{req.params.*}}`, `{{req.query.*}}`, `{{req.headers.*}}`, `{{req.body}}`).
    pub fn sample_template() -> Self {
        let body = serde_json::json!({
            "message": "Rendered with Template mode",
            "method": "{{req.method}}",
            "path": "{{req.path}}",
            "routeParamId": "{{req.params.id}}",
            "queryFilter": "{{req.query.filter}}",
            "userAgent": "{{req.headers.user-agent}}",
            "bodyReceived": "{{req.body}}"
        });
        let body_pretty = serde_json::to_string_pretty(&body).unwrap_or_default();

        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name: "Sample: Template (Request Echo)".to_string(),
            enabled: true,
            priority: 0,
            stop_processing: true,
            rule: MockRequestRule {
                methods: vec!["GET".to_string(), "POST".to_string()],
                path: MockPathMatcher::Pattern("/api/template/:id".to_string()),
                when: Some(MockConditionGroup {
                    combinator: ConditionCombinator::All,
                    negate: false,
                    conditions: Vec::new(),
                }),
                ..Default::default()
            },
            response: MockResponseSpec {
                mode: MockResponseMode::Template,
                status: 200,
                headers: HashMap::from([
                    ("Content-Type".to_string(), "application/json".to_string()),
                    ("X-Request-Method".to_string(), "{{req.method}}".to_string()),
                ]),
                body: body_pretty,
                ..Default::default()
            },
        }
    }

    /// Sample rule demonstrating built-in `{{$uuid}}`, `{{$isoTimestamp}}`, and `{{$faker.*}}` generators.
    pub fn sample_faker() -> Self {
        let body = serde_json::json!({
            "id": "{{$uuid}}",
            "createdAt": "{{$isoTimestamp}}",
            "firstName": "{{$faker.person.firstName}}",
            "lastName": "{{$faker.person.lastName}}",
            "fullName": "{{$faker.person.fullName}}",
            "email": "{{$faker.internet.email}}",
            "jobTitle": "{{$faker.person.jobTitle}}",
            "company": "{{$faker.company.name}}",
            "city": "{{$faker.location.city}}",
            "country": "{{$faker.location.country}}",
            "balance": "{{$faker.commerce.price}}"
        });
        let body_pretty = serde_json::to_string_pretty(&body).unwrap_or_default();

        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name: "Sample: Faker (Dynamic Data)".to_string(),
            enabled: true,
            priority: 0,
            stop_processing: true,
            rule: MockRequestRule {
                methods: vec!["GET".to_string()],
                path: MockPathMatcher::Exact("/api/faker/profile".to_string()),
                when: Some(MockConditionGroup {
                    combinator: ConditionCombinator::All,
                    negate: false,
                    conditions: Vec::new(),
                }),
                ..Default::default()
            },
            response: MockResponseSpec {
                mode: MockResponseMode::Template,
                status: 200,
                headers: HashMap::from([("Content-Type".to_string(), "application/json".to_string())]),
                body: body_pretty,
                ..Default::default()
            },
        }
    }

    /// Sample rule for `GET /api/users` (list all) and `POST /api/users` (insert)
    /// backed by the stateful `sample_users` inline JSON dataset.
    pub fn sample_dataset_crud_collection() -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name: "Sample: Dataset CRUD (List / Create)".to_string(),
            enabled: true,
            priority: 0,
            stop_processing: true,
            rule: MockRequestRule {
                methods: vec!["GET".to_string(), "POST".to_string()],
                path: MockPathMatcher::Exact("/api/users".to_string()),
                when: Some(MockConditionGroup {
                    combinator: ConditionCombinator::All,
                    negate: false,
                    conditions: Vec::new(),
                }),
                ..Default::default()
            },
            response: MockResponseSpec {
                mode: MockResponseMode::Dataset,
                status: 200,
                headers: HashMap::from([("Content-Type".to_string(), "application/json".to_string())]),
                body: String::new(),
                dataset_name: Some("sample_users".to_string()),
                ..Default::default()
            },
        }
    }

    /// Sample rule for `GET/PUT/PATCH/DELETE /api/users/:id`
    /// backed by the stateful `sample_users` inline JSON dataset.
    pub fn sample_dataset_crud_item() -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name: "Sample: Dataset CRUD (Get / Update / Delete)".to_string(),
            enabled: true,
            priority: 0,
            stop_processing: true,
            rule: MockRequestRule {
                methods: vec![
                    "GET".to_string(),
                    "PUT".to_string(),
                    "PATCH".to_string(),
                    "DELETE".to_string(),
                ],
                path: MockPathMatcher::Pattern("/api/users/:id".to_string()),
                when: Some(MockConditionGroup {
                    combinator: ConditionCombinator::All,
                    negate: false,
                    conditions: Vec::new(),
                }),
                ..Default::default()
            },
            response: MockResponseSpec {
                mode: MockResponseMode::Dataset,
                status: 200,
                headers: HashMap::from([("Content-Type".to_string(), "application/json".to_string())]),
                body: String::new(),
                dataset_name: Some("sample_users".to_string()),
                ..Default::default()
            },
        }
    }

    /// Sample rule demonstrating a file-backed CSV dataset (`sample_products`)
    /// with round-robin `{{data.*}}` row templating.
    pub fn sample_dataset_file_round_robin() -> Self {
        let body = serde_json::json!({
            "sku": "{{data.sku}}",
            "name": "{{data.name}}",
            "category": "{{data.category}}",
            "price": "{{data.price}}",
            "note": "Each request advances to the next row in sample-products.csv"
        });
        let body_pretty = serde_json::to_string_pretty(&body).unwrap_or_default();

        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name: "Sample: Dataset CSV (Round-Robin)".to_string(),
            enabled: true,
            priority: 0,
            stop_processing: true,
            rule: MockRequestRule {
                methods: vec!["GET".to_string()],
                path: MockPathMatcher::Exact("/api/products/next".to_string()),
                when: Some(MockConditionGroup {
                    combinator: ConditionCombinator::All,
                    negate: false,
                    conditions: Vec::new(),
                }),
                ..Default::default()
            },
            response: MockResponseSpec {
                mode: MockResponseMode::Dataset,
                status: 200,
                headers: HashMap::from([("Content-Type".to_string(), "application/json".to_string())]),
                body: body_pretty,
                dataset_name: Some("sample_products".to_string()),
                ..Default::default()
            },
        }
    }

    /// Sample rule demonstrating `deno_core` JS scripting with request validation,
    /// conditional HTTP status codes, and computed response fields.
    pub fn sample_script_logic() -> Self {
        let script = r#"let payload = null;
try {
  payload = req.json();
} catch (_) {
  respond({
    status: 400,
    headers: { "Content-Type": "application/json" },
    body: { error: "Invalid JSON body" }
  });
  return;
}

const qty = Number(payload?.quantity ?? 0);
const unitPrice = Number(payload?.unitPrice ?? 0);

if (!payload?.item || qty <= 0) {
  respond({
    status: 422,
    headers: { "Content-Type": "application/json" },
    body: {
      error: "Validation failed: 'item' is required and 'quantity' must be > 0",
      received: payload
    }
  });
  return;
}

const subtotal = +(qty * unitPrice).toFixed(2);
respond({
  status: 201,
  headers: {
    "Content-Type": "application/json",
    "X-Mock-Engine": "deno_core"
  },
  body: {
    orderId: "ORD-" + Math.floor(100000 + Math.random() * 900000),
    item: payload.item,
    quantity: qty,
    unitPrice,
    subtotal,
    status: "accepted"
  }
});"#;

        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name: "Sample: JS Script (Conditional Logic)".to_string(),
            enabled: true,
            priority: 0,
            stop_processing: true,
            rule: MockRequestRule {
                methods: vec!["POST".to_string()],
                path: MockPathMatcher::Exact("/api/script/orders".to_string()),
                when: Some(MockConditionGroup {
                    combinator: ConditionCombinator::All,
                    negate: false,
                    conditions: Vec::new(),
                }),
                ..Default::default()
            },
            response: MockResponseSpec {
                mode: MockResponseMode::Script,
                status: 201,
                headers: HashMap::from([("Content-Type".to_string(), "application/json".to_string())]),
                script: script.to_string(),
                ..Default::default()
            },
        }
    }

    /// Sample rule demonstrating `File / Binary` mode serving a PNG file from disk.
    pub fn sample_binary_file(file_path: String) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name: "Sample: Binary File (PNG)".to_string(),
            enabled: true,
            priority: 0,
            stop_processing: true,
            rule: MockRequestRule {
                methods: vec!["GET".to_string()],
                path: MockPathMatcher::Exact("/assets/avatar.png".to_string()),
                when: Some(MockConditionGroup {
                    combinator: ConditionCombinator::All,
                    negate: false,
                    conditions: Vec::new(),
                }),
                ..Default::default()
            },
            response: MockResponseSpec {
                mode: MockResponseMode::File,
                status: 200,
                headers: HashMap::new(),
                body: String::new(),
                file_path: Some(file_path),
                ..Default::default()
            },
        }
    }
}

/// Starter CSV content provisioned for the `sample_products` file-backed dataset example.
pub const SAMPLE_PRODUCTS_CSV: &str = "sku,name,category,price\n\
SKU-101,Mechanical Keyboard,Peripherals,149.00\n\
SKU-102,4K USB-C Monitor,Displays,429.50\n\
SKU-103,Noise-Canceling Headset,Audio,249.99\n";

/// Minimal valid 1x1 PNG image provisioned for the Binary File mock example.
pub const SAMPLE_PNG_BYTES: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00, 0x00, 0x90, 0x77, 0x53,
    0xDE, 0x00, 0x00, 0x00, 0x0C, 0x49, 0x44, 0x41, 0x54, 0x08, 0xD7, 0x63, 0x60, 0x60, 0xF8, 0x0F,
    0x00, 0x01, 0x04, 0x01, 0x00, 0x1A, 0x70, 0x0D, 0x44, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4E,
    0x44, 0xAE, 0x42, 0x60, 0x82,
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum MockDatasetSource {
    InlineJson {
        rows: Vec<serde_json::Value>,
        #[serde(default)]
        stateful_crud: bool,
        #[serde(default = "default_id_field")]
        id_field: String,
    },
    File {
        path: String,
        #[serde(default)]
        stateful_crud: bool,
        #[serde(default = "default_id_field")]
        id_field: String,
    },
}

fn default_id_field() -> String {
    "id".to_string()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MockDatasetConfig {
    pub name: String,
    pub source: MockDatasetSource,
}

impl MockDatasetConfig {
    /// Starter inline JSON dataset (`sample_users`) configured for stateful CRUD.
    pub fn sample_users_inline() -> Self {
        Self {
            name: "sample_users".to_string(),
            source: MockDatasetSource::InlineJson {
                rows: vec![
                    serde_json::json!({
                        "id": "1",
                        "name": "Alice Chen",
                        "email": "alice@example.com",
                        "role": "admin"
                    }),
                    serde_json::json!({
                        "id": "2",
                        "name": "Bob Patel",
                        "email": "bob@example.com",
                        "role": "editor"
                    }),
                    serde_json::json!({
                        "id": "3",
                        "name": "Carol Diaz",
                        "email": "carol@example.com",
                        "role": "viewer"
                    }),
                ],
                stateful_crud: true,
                id_field: "id".to_string(),
            },
        }
    }

    /// Starter file-backed CSV dataset (`sample_products`) for round-robin `{{data.*}}` templating.
    pub fn sample_products_file(path: String) -> Self {
        Self {
            name: "sample_products".to_string(),
            source: MockDatasetSource::File {
                path,
                stateful_crud: false,
                id_field: "sku".to_string(),
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum MockUnmatchedPolicy {
    #[default]
    NotFound,
    ProxyPassthrough {
        target_base_url: String,
    },
    StaticOk,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MockServerConfigFile {
    #[serde(default = "default_version")]
    pub version: u32,
    #[serde(default = "default_host")]
    pub host: String,
    #[serde(default = "default_port")]
    pub port: u16,
    #[serde(default = "default_max_body_bytes")]
    pub max_body_bytes: usize,
    #[serde(default)]
    pub cors_preflight: bool,
    #[serde(default)]
    pub unmatched: MockUnmatchedPolicy,
    #[serde(default)]
    pub datasets: Vec<MockDatasetConfig>,
    #[serde(default)]
    pub routes: Vec<MockRouteRule>,
}

fn default_version() -> u32 {
    1
}
fn default_host() -> String {
    "127.0.0.1".to_string()
}
fn default_port() -> u16 {
    18080
}
fn default_max_body_bytes() -> usize {
    DEFAULT_MAX_BODY_BYTES
}

impl Default for MockServerConfigFile {
    fn default() -> Self {
        Self {
            version: 1,
            host: default_host(),
            port: default_port(),
            max_body_bytes: DEFAULT_MAX_BODY_BYTES,
            cors_preflight: false,
            unmatched: MockUnmatchedPolicy::NotFound,
            datasets: Vec::new(),
            routes: Vec::new(),
        }
    }
}

impl MockServerConfigFile {
    pub fn from_json_str(raw: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(raw)
    }

    pub fn to_json_pretty(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_toml_str(raw: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(raw)
    }

    pub fn to_toml_pretty(&self) -> Result<String, toml::ser::Error> {
        toml::to_string_pretty(self)
    }

    pub fn from_str_auto(raw: &str, path_hint: Option<&std::path::Path>) -> anyhow::Result<Self> {
        let is_toml = path_hint
            .and_then(|p| p.extension())
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("toml"))
            .unwrap_or_else(|| !raw.trim_start().starts_with('{'));
        if is_toml {
            Self::from_toml_str(raw).map_err(|e| anyhow::anyhow!("Invalid mock TOML: {e}"))
        } else {
            Self::from_json_str(raw).map_err(|e| anyhow::anyhow!("Invalid mock JSON: {e}"))
        }
    }

    pub fn to_string_for_path(&self, path: &std::path::Path) -> anyhow::Result<String> {
        let is_toml = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("toml"))
            .unwrap_or(true);
        if is_toml {
            self.to_toml_pretty().map_err(|e| anyhow::anyhow!("{e}"))
        } else {
            self.to_json_pretty().map_err(|e| anyhow::anyhow!("{e}"))
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct IncomingMockRequest {
    pub method: String,
    pub raw_path: String,
    pub path: String,
    pub query: HashMap<String, String>,
    pub headers: HashMap<String, String>,
    pub body: String,
    pub client_ip: Option<String>,
}

impl IncomingMockRequest {
    pub fn new(method: impl Into<String>, raw_path: impl Into<String>) -> Self {
        let raw = raw_path.into();
        let (path, query) = parse_query_string(&raw);
        Self {
            method: method.into().to_uppercase(),
            raw_path: raw,
            path,
            query,
            headers: HashMap::new(),
            body: String::new(),
            client_ip: None,
        }
    }

    pub fn header_ci(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

#[derive(Debug, Clone)]
pub struct MatchedRoute<'a> {
    pub rule: &'a MockRouteRule,
    pub path_params: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MockHitLog {
    pub timestamp: String,
    pub method: String,
    pub path: String,
    pub matched_route: Option<String>,
    pub status: u16,
    pub duration_ms: u64,
    #[serde(default)]
    pub request_headers: HashMap<String, String>,
    #[serde(default)]
    pub request_body_preview: String,
    #[serde(default)]
    pub response_body_preview: String,
}

/// Split `/users?role=admin&page=2` into `("/users", {"role": "admin", "page": "2"})`.
pub fn parse_query_string(raw_path: &str) -> (String, HashMap<String, String>) {
    let mut query = HashMap::new();
    let Some((path, qs)) = raw_path.split_once('?') else {
        return (raw_path.to_string(), query);
    };
    for pair in qs.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        let k_dec = url::form_urlencoded::parse(k.as_bytes())
            .map(|(dk, _)| dk.into_owned())
            .next()
            .unwrap_or_else(|| k.to_string());
        let v_dec = url::form_urlencoded::parse(v.as_bytes())
            .map(|(dv, _)| dv.into_owned())
            .next()
            .unwrap_or_else(|| v.to_string());
        query.insert(k_dec, v_dec);
    }
    (path.to_string(), query)
}

/// Match a `MockPathMatcher` against a normalized URL path (without query string).
pub fn match_path(matcher: &MockPathMatcher, path: &str) -> Option<HashMap<String, String>> {
    match matcher {
        MockPathMatcher::Exact(expected) => {
            if expected == path {
                Some(HashMap::new())
            } else {
                None
            }
        }
        MockPathMatcher::Pattern(pattern) => match_pattern_segments(pattern, path),
        MockPathMatcher::Regex(pat) => {
            let re = Regex::new(pat).ok()?;
            let caps = re.captures(path)?;
            let mut params = HashMap::new();
            for name in re.capture_names().flatten() {
                if let Some(m) = caps.name(name) {
                    params.insert(name.to_string(), m.as_str().to_string());
                }
            }
            Some(params)
        }
    }
}

fn match_pattern_segments(pattern: &str, path: &str) -> Option<HashMap<String, String>> {
    let pat_segs: Vec<&str> = pattern.trim_start_matches('/').split('/').collect();
    let path_segs: Vec<&str> = path.trim_start_matches('/').split('/').collect();
    let mut params = HashMap::new();

    if pat_segs.last() == Some(&"**") {
        let prefix_len = pat_segs.len() - 1;
        if path_segs.len() < prefix_len {
            return None;
        }
        for i in 0..prefix_len {
            if !match_single_segment(pat_segs[i], path_segs[i], &mut params) {
                return None;
            }
        }
        params.insert("*".to_string(), path_segs[prefix_len..].join("/"));
        return Some(params);
    }

    if pat_segs.len() != path_segs.len() {
        return None;
    }

    for (p, actual) in pat_segs.iter().zip(path_segs.iter()) {
        if !match_single_segment(p, actual, &mut params) {
            return None;
        }
    }
    Some(params)
}

fn match_single_segment(pat: &str, actual: &str, params: &mut HashMap<String, String>) -> bool {
    if pat == "*" {
        return true;
    }
    if let Some(name) = pat.strip_prefix(':') {
        if !name.is_empty() && !actual.is_empty() {
            params.insert(name.to_string(), actual.to_string());
            return true;
        }
        return false;
    }
    if let Some(name) = pat.strip_prefix('{').and_then(|s| s.strip_suffix('}')) {
        if !name.is_empty() && !actual.is_empty() {
            params.insert(name.to_string(), actual.to_string());
            return true;
        }
        return false;
    }
    pat == actual
}

fn eval_operator_cs(
    actual: Option<&str>,
    op: MatchOperator,
    expected: &str,
    case_sensitive: bool,
) -> bool {
    match op {
        MatchOperator::Exists => actual.is_some(),
        MatchOperator::NotExists => actual.is_none(),
        MatchOperator::Equals => actual
            .map(|v| {
                if case_sensitive {
                    v == expected
                } else {
                    v.eq_ignore_ascii_case(expected)
                }
            })
            .unwrap_or(false),
        MatchOperator::NotEquals => actual
            .map(|v| {
                if case_sensitive {
                    v != expected
                } else {
                    !v.eq_ignore_ascii_case(expected)
                }
            })
            .unwrap_or(false),
        MatchOperator::Contains => actual
            .map(|v| {
                if case_sensitive {
                    v.contains(expected)
                } else {
                    v.to_lowercase().contains(&expected.to_lowercase())
                }
            })
            .unwrap_or(false),
        MatchOperator::NotContains => actual
            .map(|v| {
                if case_sensitive {
                    !v.contains(expected)
                } else {
                    !v.to_lowercase().contains(&expected.to_lowercase())
                }
            })
            .unwrap_or(false),
        MatchOperator::StartsWith => actual
            .map(|v| {
                if case_sensitive {
                    v.starts_with(expected)
                } else {
                    v.to_lowercase().starts_with(&expected.to_lowercase())
                }
            })
            .unwrap_or(false),
        MatchOperator::EndsWith => actual
            .map(|v| {
                if case_sensitive {
                    v.ends_with(expected)
                } else {
                    v.to_lowercase().ends_with(&expected.to_lowercase())
                }
            })
            .unwrap_or(false),
        MatchOperator::Regex => actual
            .and_then(|v| {
                let pat = if case_sensitive {
                    expected.to_string()
                } else {
                    format!("(?i){expected}")
                };
                Regex::new(&pat).ok().map(|re| re.is_match(v))
            })
            .unwrap_or(false),
        MatchOperator::Gt | MatchOperator::Gte | MatchOperator::Lt | MatchOperator::Lte => {
            let Some(a_num) = actual.and_then(|v| v.trim().parse::<f64>().ok()) else {
                return false;
            };
            let Ok(b_num) = expected.trim().parse::<f64>() else {
                return false;
            };
            match op {
                MatchOperator::Gt => a_num > b_num,
                MatchOperator::Gte => a_num >= b_num,
                MatchOperator::Lt => a_num < b_num,
                MatchOperator::Lte => a_num <= b_num,
                _ => false,
            }
        }
    }
}

fn eval_operator(actual: Option<&str>, op: MatchOperator, expected: &str) -> bool {
    eval_operator_cs(actual, op, expected, true)
}

fn extract_cookie_value(cookie_header: Option<&str>, name: &str) -> Option<String> {
    let header = cookie_header?;
    for pair in header.split(';') {
        if let Some((k, v)) = pair.trim().split_once('=') {
            if k.trim() == name {
                return Some(v.trim().to_string());
            }
        }
    }
    None
}

fn eval_condition(
    cond: &MockCondition,
    req: &IncomingMockRequest,
    path_params: &HashMap<String, String>,
) -> bool {
    let owned: Option<String> = match cond.target {
        ConditionTarget::Method => Some(req.method.clone()),
        ConditionTarget::Path => Some(req.path.clone()),
        ConditionTarget::ClientIp => req.client_ip.clone(),
        ConditionTarget::RouteParam => path_params.get(&cond.property).cloned(),
        ConditionTarget::Query => req.query.get(&cond.property).cloned(),
        ConditionTarget::Header => req.header_ci(&cond.property).map(str::to_string),
        ConditionTarget::Cookie => {
            extract_cookie_value(req.header_ci("cookie"), &cond.property)
        }
        ConditionTarget::BodyText => Some(req.body.clone()),
        ConditionTarget::BodyJsonPath => serde_json::from_str::<serde_json::Value>(&req.body)
            .ok()
            .and_then(|json| extract_json_path_value(&json, &cond.property)),
    };
    eval_operator_cs(
        owned.as_deref(),
        cond.operator,
        &cond.value,
        cond.case_sensitive,
    )
}

/// Evaluate an Outlook-style nested `ALL` / `ANY` / `NOT` condition group.
pub fn eval_condition_group(
    group: &MockConditionGroup,
    req: &IncomingMockRequest,
    path_params: &HashMap<String, String>,
) -> bool {
    if group.conditions.is_empty() {
        return !group.negate;
    }
    let raw = match group.combinator {
        ConditionCombinator::All => group.conditions.iter().all(|node| match node {
            MockConditionNode::Leaf(c) => eval_condition(c, req, path_params),
            MockConditionNode::Group(g) => eval_condition_group(g, req, path_params),
        }),
        ConditionCombinator::Any => group.conditions.iter().any(|node| match node {
            MockConditionNode::Leaf(c) => eval_condition(c, req, path_params),
            MockConditionNode::Group(g) => eval_condition_group(g, req, path_params),
        }),
    };
    if group.negate {
        !raw
    } else {
        raw
    }
}

/// Extract a scalar/JSON value at a simple dot/bracket path such as `user.role` or `$.items[0].id`.
pub fn extract_json_path_value(root: &serde_json::Value, path: &str) -> Option<String> {
    let cleaned = path.trim().trim_start_matches('$').trim_start_matches('.');
    if cleaned.is_empty() {
        return Some(json_value_to_string(root));
    }
    let mut curr = root;
    for part in cleaned.split('.') {
        if let Some((field, rest)) = part.split_once('[') {
            if !field.is_empty() {
                curr = curr.get(field)?;
            }
            let idx_str = rest.strip_suffix(']')?;
            let idx: usize = idx_str.parse().ok()?;
            curr = curr.get(idx)?;
        } else {
            curr = curr.get(part)?;
        }
    }
    Some(json_value_to_string(curr))
}

fn json_value_to_string(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Null => "null".to_string(),
        other => other.to_string(),
    }
}

fn match_body(matcher: &MockBodyMatcher, body: &str) -> bool {
    match matcher {
        MockBodyMatcher::Exact { value } => body == value,
        MockBodyMatcher::Contains { value } => body.contains(value),
        MockBodyMatcher::Regex { pattern } => Regex::new(pattern)
            .map(|re| re.is_match(body))
            .unwrap_or(false),
        MockBodyMatcher::JsonPath {
            path,
            operator,
            value,
        } => {
            let Ok(json) = serde_json::from_str::<serde_json::Value>(body) else {
                return false;
            };
            let extracted = extract_json_path_value(&json, path);
            eval_operator(extracted.as_deref(), *operator, value)
        }
    }
}

/// Evaluate all enabled routes against an incoming request, choosing the highest-priority
/// and most-specific matching rule.
pub fn match_route<'a>(
    routes: &'a [MockRouteRule],
    req: &IncomingMockRequest,
) -> Option<MatchedRoute<'a>> {
    let mut candidates: Vec<(i32, u8, usize, MatchedRoute<'a>)> = Vec::new();

    for rule in routes {
        if !rule.enabled {
            continue;
        }
        let r = &rule.rule;
        let method_ok = r.methods.is_empty()
            || r.methods
                .iter()
                .any(|m| m == "*" || m.eq_ignore_ascii_case(&req.method));
        if !method_ok {
            continue;
        }

        let Some(path_params) = match_path(&r.path, &req.path) else {
            continue;
        };

        let query_ok = r.query.iter().all(|qm| {
            let actual = req.query.get(&qm.name).map(String::as_str);
            eval_operator(actual, qm.operator, &qm.value)
        });
        if !query_ok {
            continue;
        }

        let headers_ok = r.headers.iter().all(|hm| {
            let actual = req.header_ci(&hm.name);
            eval_operator(actual, hm.operator, &hm.value)
        });
        if !headers_ok {
            continue;
        }

        if let Some(bm) = &r.body {
            if !match_body(bm, &req.body) {
                continue;
            }
        }

        if let Some(when) = &r.when {
            if !eval_condition_group(when, req, &path_params) {
                continue;
            }
        }

        let matcher_count = r.query.len()
            + r.headers.len()
            + usize::from(r.body.is_some())
            + r.when.as_ref().map(|w| w.conditions.len()).unwrap_or(0);
        candidates.push((
            rule.priority,
            r.path.specificity(),
            matcher_count,
            MatchedRoute { rule, path_params },
        ));
    }

    candidates.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| b.1.cmp(&a.1))
            .then_with(|| b.2.cmp(&a.2))
    });

    candidates
        .into_iter()
        .next()
        .map(|(_, _, _, matched)| matched)
}

/// Evaluate enabled rules strictly top-to-bottom (with optional `priority` override),
/// supporting Outlook-style `stop_processing`: non-stopping rules accumulate and continue
/// until a rule with `stop_processing = true` is reached.
pub fn evaluate_routes<'a>(
    routes: &'a [MockRouteRule],
    req: &IncomingMockRequest,
) -> Vec<MatchedRoute<'a>> {
    let mut ordered: Vec<(usize, &'a MockRouteRule)> = routes
        .iter()
        .enumerate()
        .filter(|(_, r)| r.enabled)
        .collect();
    ordered.sort_by(|(idx_a, a), (idx_b, b)| b.priority.cmp(&a.priority).then(idx_a.cmp(idx_b)));

    let mut matched = Vec::new();
    for (_, rule) in ordered {
        let r = &rule.rule;
        let method_ok = r.methods.is_empty()
            || r.methods
                .iter()
                .any(|m| m == "*" || m.eq_ignore_ascii_case(&req.method));
        if !method_ok {
            continue;
        }

        let Some(path_params) = match_path(&r.path, &req.path) else {
            continue;
        };

        let query_ok = r.query.iter().all(|qm| {
            let actual = req.query.get(&qm.name).map(String::as_str);
            eval_operator(actual, qm.operator, &qm.value)
        });
        if !query_ok {
            continue;
        }

        let headers_ok = r.headers.iter().all(|hm| {
            let actual = req.header_ci(&hm.name);
            eval_operator(actual, hm.operator, &hm.value)
        });
        if !headers_ok {
            continue;
        }

        if let Some(bm) = &r.body {
            if !match_body(bm, &req.body) {
                continue;
            }
        }

        if let Some(when) = &r.when {
            if !eval_condition_group(when, req, &path_params) {
                continue;
            }
        }

        let stop = rule.stop_processing;
        matched.push(MatchedRoute { rule, path_params });
        if stop {
            break;
        }
    }
    matched
}

/// Render a mock response template using `TemplateContext` plus injected request, path param,
/// and optional dataset row variables (`{{req.method}}`, `{{req.params.id}}`, `{{data.name}}`, `{{$faker.*}}`).
pub fn render_mock_template(
    template: &str,
    req: &IncomingMockRequest,
    path_params: &HashMap<String, String>,
    data_row: Option<&HashMap<String, String>>,
    extra_vars: &HashMap<String, String>,
) -> String {
    let mut ctx = TemplateContext::new();
    for (k, v) in extra_vars {
        ctx.collection_vars.insert(k.clone(), v.clone());
    }
    ctx.request_vars
        .insert("req.method".to_string(), req.method.clone());
    ctx.request_vars
        .insert("req.path".to_string(), req.path.clone());
    ctx.request_vars
        .insert("req.body".to_string(), req.body.clone());

    for (k, v) in path_params {
        ctx.request_vars
            .insert(format!("req.params.{k}"), v.clone());
    }
    for (k, v) in &req.query {
        ctx.request_vars.insert(format!("req.query.{k}"), v.clone());
    }
    for (k, v) in &req.headers {
        ctx.request_vars
            .insert(format!("req.headers.{}", k.to_lowercase()), v.clone());
    }
    if let Some(row) = data_row {
        for (k, v) in row {
            ctx.request_vars.insert(format!("data.{k}"), v.clone());
        }
    }

    ctx.render(template)
}

/// Convert Aura collection requests into a portable `MockServerConfigFile`.
pub fn generate_mock_config_from_requests(requests: &[AuraRequest]) -> MockServerConfigFile {
    let mut cfg = MockServerConfigFile::default();
    for req in requests {
        let path = extract_path_from_request_url(&req.url);
        let body = serde_json::json!({
            "mock": true,
            "request": req.name,
            "method": req.method.as_str(),
            "path": path,
            "id": "{{$uuid}}",
            "timestamp": "{{$isoTimestamp}}"
        })
        .to_string();
        let headers = HashMap::from([("Content-Type".to_string(), "application/json".to_string())]);

        let mut rule = MockRouteRule::simple(req.method.as_str(), path, 200, body);
        rule.name = req.name.clone();
        rule.response.headers = headers;
        rule.response.mode = MockResponseMode::Template;
        cfg.routes.push(rule);
    }
    cfg
}

fn extract_path_from_request_url(raw_url: &str) -> String {
    if let Ok(parsed) = Url::parse(raw_url) {
        return parsed.path().to_string();
    }
    // Handle templated URLs like `{{base_url}}/users/:id`
    if let Some(idx) = raw_url.find("://") {
        let rest = &raw_url[idx + 3..];
        if let Some(slash) = rest.find('/') {
            return rest[slash..].split('?').next().unwrap_or("/").to_string();
        }
        return "/".to_string();
    }
    if let Some(idx) = raw_url.find('/') {
        raw_url[idx..].split('?').next().unwrap_or("/").to_string()
    } else {
        "/".to_string()
    }
}

pub fn http_status_reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        201 => "Created",
        202 => "Accepted",
        204 => "No Content",
        301 => "Moved Permanently",
        302 => "Found",
        304 => "Not Modified",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        409 => "Conflict",
        422 => "Unprocessable Entity",
        429 => "Too Many Requests",
        500 => "Internal Server Error",
        502 => "Bad Gateway",
        503 => "Service Unavailable",
        504 => "Gateway Timeout",
        _ => "OK",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_path_params_and_wildcards_with_priority() {
        let mut r_pattern = MockRouteRule::simple("GET", "/users/:id", 200, "pattern");
        r_pattern.priority = 0;

        let mut r_exact = MockRouteRule::simple("GET", "/users/me", 200, "exact");
        r_exact.priority = 0;

        let routes = vec![r_pattern, r_exact];
        let req_me = IncomingMockRequest::new("GET", "/users/me");
        let matched_me = match_route(&routes, &req_me).unwrap();
        assert_eq!(matched_me.rule.response.body, "exact");

        let req_42 = IncomingMockRequest::new("GET", "/users/42?verbose=true");
        let matched_42 = match_route(&routes, &req_42).unwrap();
        assert_eq!(matched_42.rule.response.body, "pattern");
        assert_eq!(
            matched_42.path_params.get("id").map(String::as_str),
            Some("42")
        );
    }

    #[test]
    fn matches_headers_query_and_json_body_rules() {
        let mut rule = MockRouteRule::simple("POST", "/orders", 201, "vip");
        rule.rule.headers.push(MockHeaderMatcher {
            name: "X-Tier".to_string(),
            operator: MatchOperator::Equals,
            value: "vip".to_string(),
        });
        rule.rule.query.push(MockQueryMatcher {
            name: "dry_run".to_string(),
            operator: MatchOperator::Equals,
            value: "false".to_string(),
        });
        rule.rule.body = Some(MockBodyMatcher::JsonPath {
            path: "$.customer.plan".to_string(),
            operator: MatchOperator::Equals,
            value: "enterprise".to_string(),
        });

        let mut req = IncomingMockRequest::new("POST", "/orders?dry_run=false");
        req.headers.insert("x-tier".to_string(), "vip".to_string());
        req.body = r#"{"customer":{"plan":"enterprise"}}"#.to_string();

        assert!(match_route(&[rule.clone()], &req).is_some());

        req.body = r#"{"customer":{"plan":"free"}}"#.to_string();
        assert!(match_route(&[rule], &req).is_none());
    }

    #[test]
    fn renders_request_vars_data_row_and_faker() {
        let mut req = IncomingMockRequest::new("GET", "/users/99?role=admin");
        req.headers
            .insert("x-req-id".to_string(), "abc".to_string());
        let params = HashMap::from([("id".to_string(), "99".to_string())]);
        let row = HashMap::from([("name".to_string(), "Alice".to_string())]);

        let out = render_mock_template(
            r#"{"id":"{{req.params.id}}","role":"{{req.query.role}}","user":"{{data.name}}","uuid":"{{$uuid}}"}"#,
            &req,
            &params,
            Some(&row),
            &HashMap::new(),
        );
        assert!(out.contains(r#""id":"99""#));
        assert!(out.contains(r#""role":"admin""#));
        assert!(out.contains(r#""user":"Alice""#));
        assert!(!out.contains("{{$uuid}}"));
    }

    #[test]
    fn evaluates_outlook_when_any_all_not_and_stop_processing() {
        let mut middleware = MockRouteRule::simple("*", "/**", 200, "");
        middleware.name = "CORS & Trace Middleware".to_string();
        middleware.stop_processing = false;
        middleware
            .response
            .headers
            .insert("X-Mock-Trace".to_string(), "1".to_string());

        let mut admin_rule = MockRouteRule::simple("GET", "/users/:id", 200, "admin-ok");
        admin_rule.name = "Admin or Debug".to_string();
        admin_rule.rule.when = Some(MockConditionGroup {
            combinator: ConditionCombinator::Any,
            negate: false,
            conditions: vec![
                MockConditionNode::Leaf(MockCondition {
                    target: ConditionTarget::Header,
                    property: "X-Role".to_string(),
                    operator: MatchOperator::Equals,
                    value: "admin".to_string(),
                    case_sensitive: false,
                }),
                MockConditionNode::Group(MockConditionGroup {
                    combinator: ConditionCombinator::All,
                    negate: false,
                    conditions: vec![
                        MockConditionNode::Leaf(MockCondition {
                            target: ConditionTarget::Query,
                            property: "debug".to_string(),
                            operator: MatchOperator::Equals,
                            value: "true".to_string(),
                            case_sensitive: false,
                        }),
                        MockConditionNode::Leaf(MockCondition {
                            target: ConditionTarget::RouteParam,
                            property: "id".to_string(),
                            operator: MatchOperator::Gt,
                            value: "10".to_string(),
                            case_sensitive: false,
                        }),
                    ],
                }),
            ],
        });

        let fallback = MockRouteRule::simple("GET", "/users/:id", 403, "forbidden");
        let routes = vec![middleware, admin_rule, fallback];

        let mut req = IncomingMockRequest::new("GET", "/users/42?debug=true");
        let matched = evaluate_routes(&routes, &req);
        assert_eq!(matched.len(), 2);
        assert_eq!(matched[0].rule.name, "CORS & Trace Middleware");
        assert_eq!(matched[1].rule.response.body, "admin-ok");

        req.raw_path = "/users/5?debug=true".to_string();
        req.path = "/users/5".to_string();
        let matched_low = evaluate_routes(&routes, &req);
        assert_eq!(matched_low.len(), 2);
        assert_eq!(matched_low[1].rule.response.status, 403);
    }

    #[test]
    fn round_trips_mock_config_toml() {
        let mut cfg = MockServerConfigFile::default();
        cfg.cors_preflight = true;
        let mut rule = MockRouteRule::simple("POST", "/items", 201, r#"{"ok":true}"#);
        rule.rule.when = Some(MockConditionGroup {
            combinator: ConditionCombinator::All,
            negate: false,
            conditions: vec![MockConditionNode::Leaf(MockCondition {
                target: ConditionTarget::BodyJsonPath,
                property: "$.price".to_string(),
                operator: MatchOperator::Gte,
                value: "100".to_string(),
                case_sensitive: false,
            })],
        });
        cfg.routes.push(rule);

        let toml_str = cfg.to_toml_pretty().expect("serialize toml");
        let parsed = MockServerConfigFile::from_str_auto(
            &toml_str,
            Some(std::path::Path::new("default.toml")),
        )
        .expect("parse toml");
        assert_eq!(parsed, cfg);
    }
}
