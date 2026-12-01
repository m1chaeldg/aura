use aura::importers::{
    import_bruno_directory, import_bruno_json, import_insomnia, import_openapi,
    import_postman_collection, import_postman_collection_with_envs, import_postman_environment,
    parse_bru_environment, parse_bru_request, parse_curl_command,
};
use aura::model::{AuthConfig, BodyType, HttpMethod, RequestProtocol};
use std::path::PathBuf;

struct TestTempDir(PathBuf);
impl TestTempDir {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!("aura_importer_test_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
    fn path(&self) -> &std::path::Path {
        &self.0
    }
}
impl Drop for TestTempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn test_curl_importer() {
    let curl_cmd = r#"curl -X POST "https://postman-echo.com/post?foo=bar" -H "Content-Type: application/json" -d '{"hello":"world"}'"#;
    let req = parse_curl_command(curl_cmd).expect("Failed to parse cURL");

    assert_eq!(req.method, HttpMethod::POST);
    assert!(req.url.contains("postman-echo.com/post"));
    assert_eq!(req.headers.len(), 1);
    assert_eq!(req.headers[0].key, "Content-Type");
    assert_eq!(req.headers[0].value, "application/json");
}

#[test]
fn test_postman_importer() {
    let json = r#"{
        "info": { "name": "Echo Service" },
        "item": [
            {
                "name": "Echo GET",
                "request": {
                    "method": "GET",
                    "url": { "raw": "https://postman-echo.com/get?a=1" }
                }
            }
        ]
    }"#;
    let col = import_postman_collection(json).expect("Failed to import Postman");
    assert_eq!(col.name, "Echo Service");
    assert_eq!(col.requests.len(), 1);
    assert_eq!(col.requests[0].method, HttpMethod::GET);
}

#[test]
fn test_insomnia_importer() {
    let json = r#"{
        "resources": [
            { "_type": "workspace", "name": "Insomnia Workspace" },
            { "_type": "request", "name": "Get Status", "method": "GET", "url": "https://api.com/status" }
        ]
    }"#;
    let col = import_insomnia(json).expect("Failed to import Insomnia");
    assert_eq!(col.name, "Insomnia Workspace");
    assert_eq!(col.requests.len(), 1);
}

#[test]
fn test_openapi_importer() {
    let json = r#"{
        "openapi": "3.0.0",
        "info": { "title": "Petstore" },
        "servers": [{ "url": "https://petstore.swagger.io/v2" }],
        "paths": {
            "/pets": {
                "get": { "operationId": "listPets" }
            }
        }
    }"#;
    let col = import_openapi(json).expect("Failed to import OpenAPI");
    assert_eq!(col.name, "Petstore");
    assert_eq!(col.requests.len(), 1);
    assert_eq!(col.requests[0].url, "https://petstore.swagger.io/v2/pets");
}

#[test]
fn test_bruno_directory_importer() {
    let tmp = TestTempDir::new();
    let root = tmp.path();

    std::fs::write(
        root.join("bruno.json"),
        r#"{"version":"1","name":"My Bruno API","type":"collection"}"#,
    )
    .unwrap();

    std::fs::write(
        root.join("collection.bru"),
        r#"auth {
  mode: bearer
}
auth:bearer {
  token: {{api_token}}
}
vars:pre-request {
  base_url: https://api.example.com
}
"#,
    )
    .unwrap();

    std::fs::write(
        root.join("01_get_users.bru"),
        r#"meta {
  name: Get Users
  type: http
  seq: 1
}

get {
  url: {{base_url}}/users
  body: none
  auth: inherit
}

params:query {
  page: 1
  ~debug: true
}

headers {
  Accept: application/json
}

assert {
  res.status: eq 200
  ~res.body.total: gt 0
}

script:pre-request {
  console.log("before");
}

tests {
  test("ok", () => {});
}
"#,
    )
    .unwrap();

    let users_dir = root.join("Users");
    std::fs::create_dir_all(&users_dir).unwrap();
    std::fs::write(
        users_dir.join("folder.bru"),
        r#"meta {
  name: User Management
  seq: 2
}
auth {
  mode: basic
}
auth:basic {
  username: admin
  password: secret
}
"#,
    )
    .unwrap();
    std::fs::write(
        users_dir.join("create_user.bru"),
        r#"meta {
  name: Create User
  type: http
  seq: 1
}

post {
  url: {{base_url}}/users
  body: json
  auth: inherit
}

body:json {
  {
    "name": "Alice"
  }
}
"#,
    )
    .unwrap();

    let env_dir = root.join("environments");
    std::fs::create_dir_all(&env_dir).unwrap();
    std::fs::write(
        env_dir.join("Production.bru"),
        r#"vars {
  base_url: https://prod.example.com
  ~disabled_var: old
}
vars:secret [
  api_token
]
"#,
    )
    .unwrap();

    let imported = import_bruno_directory(root).expect("Failed to import Bruno dir");
    assert_eq!(imported.collection.name, "My Bruno API");
    assert_eq!(
        imported.collection.auth,
        AuthConfig::Bearer {
            token: "{{api_token}}".to_string()
        }
    );
    assert_eq!(
        imported
            .collection
            .variables
            .get("base_url")
            .map(String::as_str),
        Some("https://api.example.com")
    );
    assert_eq!(imported.collection.requests.len(), 1);
    let r1 = &imported.collection.requests[0];
    assert_eq!(r1.name, "Get Users");
    assert_eq!(r1.method, HttpMethod::GET);
    assert_eq!(r1.params.len(), 2);
    assert!(r1.params[0].enabled);
    assert!(!r1.params[1].enabled);
    assert_eq!(r1.scripts.assertions.len(), 2);
    assert!(r1.scripts.assertions[0].enabled);
    assert!(!r1.scripts.assertions[1].enabled);
    assert!(r1.scripts.pre_request.contains("before"));
    assert!(r1.scripts.tests.contains("test(\"ok\""));

    assert_eq!(imported.collection.folders.len(), 1);
    let folder = &imported.collection.folders[0];
    assert_eq!(folder.name, "User Management");
    assert_eq!(
        folder.auth,
        AuthConfig::Basic {
            username: "admin".to_string(),
            password: "secret".to_string()
        }
    );
    assert_eq!(folder.requests.len(), 1);
    assert_eq!(folder.requests[0].method, HttpMethod::POST);
    assert!(matches!(folder.requests[0].body, BodyType::Json(_)));

    assert_eq!(imported.environments.len(), 1);
    let env = &imported.environments[0];
    assert_eq!(env.name, "Production");
    assert!(env
        .variables
        .iter()
        .any(|v| v.key == "api_token" && v.is_secret));
    assert!(env
        .variables
        .iter()
        .any(|v| v.key == "disabled_var" && !v.enabled));
}

#[test]
fn test_bruno_json_and_single_bru_importer() {
    let json = r#"{
        "name": "Bruno JSON Export",
        "version": "1",
        "items": [
            {
                "type": "graphql-request",
                "name": "Get Viewer",
                "seq": 1,
                "request": {
                    "url": "https://api.example.com/graphql",
                    "method": "POST",
                    "auth": { "mode": "bearer", "bearer": { "token": "tok123" } },
                    "body": {
                        "mode": "graphql",
                        "graphql": { "query": "query { viewer { id } }", "variables": "{}" }
                    },
                    "assertions": [
                        { "name": "res.status", "value": "eq 200", "enabled": true }
                    ]
                }
            }
        ],
        "environments": [
            {
                "name": "Staging",
                "variables": [
                    { "name": "host", "value": "staging.example.com", "enabled": true, "secret": false }
                ]
            }
        ]
    }"#;

    let res = import_bruno_json(json).expect("Failed to import Bruno JSON");
    assert_eq!(res.collection.name, "Bruno JSON Export");
    assert_eq!(res.collection.requests.len(), 1);
    let req = &res.collection.requests[0];
    assert_eq!(req.protocol, RequestProtocol::Graphql);
    assert!(matches!(req.body, BodyType::GraphQL { .. }));
    assert_eq!(
        req.auth,
        AuthConfig::Bearer {
            token: "tok123".to_string()
        }
    );
    assert_eq!(req.scripts.assertions.len(), 1);
    assert_eq!(res.environments.len(), 1);
    assert_eq!(res.environments[0].name, "Staging");

    let single = parse_bru_request(
        "meta {\n  name: Ping\n}\nget {\n  url: https://example.com/ping\n}\n",
        "Fallback",
    )
    .expect("parse_bru_request");
    assert_eq!(single.name, "Ping");
    assert_eq!(single.url, "https://example.com/ping");

    let env = parse_bru_environment("Local", "vars {\n  port: 8080\n}\n");
    assert_eq!(env.variables.len(), 1);
    assert_eq!(env.variables[0].value, "8080");
}

#[test]
fn test_postman_full_parity_and_environment() {
    let col_json = r#"{
        "info": { "name": "Full Postman" },
        "auth": {
            "type": "bearer",
            "bearer": [{ "key": "token", "value": "col-token" }]
        },
        "variable": [
            { "key": "baseUrl", "value": "https://api.example.com" }
        ],
        "item": [
            {
                "name": "Upload",
                "event": [
                    { "listen": "prerequest", "script": { "exec": ["console.log('pre');"] } },
                    { "listen": "test", "script": { "exec": ["pm.test('200', () => {});"] } }
                ],
                "request": {
                    "method": "POST",
                    "url": { "raw": "{{baseUrl}}/upload" },
                    "body": {
                        "mode": "formdata",
                        "formdata": [
                            { "key": "file", "type": "file", "src": "/tmp/a.png" },
                            { "key": "title", "type": "text", "value": "hello" }
                        ]
                    }
                }
            }
        ]
    }"#;

    let res = import_postman_collection_with_envs(col_json).expect("Postman collection");
    let col = res.collection.expect("collection");
    assert_eq!(
        col.auth,
        AuthConfig::Bearer {
            token: "col-token".to_string()
        }
    );
    assert_eq!(
        col.variables.get("baseUrl").map(String::as_str),
        Some("https://api.example.com")
    );
    let req = &col.requests[0];
    assert!(matches!(req.body, BodyType::Multipart(ref p) if p.len() == 2));
    assert!(req.scripts.pre_request.contains("console.log('pre')"));
    assert!(req.scripts.tests.contains("pm.test"));

    let env_json = r#"{
        "name": "Postman Prod",
        "_postman_variable_scope": "environment",
        "values": [
            { "key": "API_KEY", "value": "xyz", "type": "secret", "enabled": true },
            { "key": "OLD", "value": "123", "type": "default", "enabled": false }
        ]
    }"#;
    let env = import_postman_environment(env_json).expect("Postman env");
    assert_eq!(env.name, "Postman Prod");
    assert_eq!(env.variables.len(), 2);
    assert!(env.variables[0].is_secret);
    assert!(!env.variables[1].enabled);
}

#[test]
fn test_curl_full_parity_chrome_multiline_and_flags() {
    let chrome_curl = "curl 'https://api.example.com/v1/items' \\\n  -H 'Authorization: Bearer my-jwt' \\\n  -H 'Content-Type: application/json' \\\n  --data-raw $'{\"name\":\"test\\nline\"}' \\\n  --compressed -k -L -m 15";
    let req = parse_curl_command(chrome_curl).expect("Chrome cURL");
    assert_eq!(req.method, HttpMethod::POST);
    assert_eq!(
        req.auth,
        AuthConfig::Bearer {
            token: "my-jwt".to_string()
        }
    );
    assert_eq!(req.settings.verify_ssl, Some(false));
    assert_eq!(req.settings.follow_redirects, Some(true));
    assert_eq!(req.settings.timeout_ms, Some(15000));
    match req.body {
        BodyType::Json(s) => assert!(s.contains("test\nline")),
        other => panic!("Expected Json body, got {other:?}"),
    }

    let form_curl = r#"curl -F "avatar=@/tmp/pic.png;type=image/png" -F "name=Bob" https://api.example.com/profile"#;
    let freq = parse_curl_command(form_curl).expect("Multipart cURL");
    assert_eq!(freq.method, HttpMethod::POST);
    match freq.body {
        BodyType::Multipart(parts) => {
            assert_eq!(parts.len(), 2);
            assert_eq!(parts[0].file_path.as_deref(), Some("/tmp/pic.png"));
            assert_eq!(parts[0].content_type.as_deref(), Some("image/png"));
            assert_eq!(parts[1].value.as_deref(), Some("Bob"));
        }
        other => panic!("Expected Multipart body, got {other:?}"),
    }

    let get_data_curl = r#"curl -G -d "q=rust" -d "limit=10" https://api.example.com/search"#;
    let greq = parse_curl_command(get_data_curl).expect("-G cURL");
    assert_eq!(greq.method, HttpMethod::GET);
    assert!(matches!(greq.body, BodyType::None));
    assert_eq!(greq.params.len(), 2);
}
