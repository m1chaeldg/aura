use aura_core::model::{AuthConfig, BodyType, HttpMethod, RequestProtocol};
use aura_sync::importers::{
    import_insomnia, import_insomnia_with_envs, import_postman_collection,
    import_postman_collection_with_envs, is_insomnia_document,
};

#[test]
fn test_insomnia_v4_json_folders_auth_bodies_envs_scripts() {
    let raw = r#"{
        "_type": "export",
        "__export_format": 4,
        "__export_source": "insomnia.desktop.app:v2023.5.8",
        "resources": [
            {
                "_id": "wrk_1",
                "_type": "workspace",
                "name": "Payments API",
                "scope": "collection"
            },
            {
                "_id": "env_base",
                "parentId": "wrk_1",
                "_type": "environment",
                "name": "Base Environment",
                "data": {
                    "base_url": "https://api.example.com",
                    "api_version": "v1"
                }
            },
            {
                "_id": "env_prod",
                "parentId": "env_base",
                "_type": "environment",
                "name": "Production",
                "isPrivate": true,
                "data": {
                    "base_url": "https://prod.example.com",
                    "token": "secret-prod"
                }
            },
            {
                "_id": "fld_users",
                "parentId": "wrk_1",
                "_type": "request_group",
                "name": "Users",
                "metaSortKey": -100,
                "authentication": {
                    "type": "bearer",
                    "token": "{{token}}"
                }
            },
            {
                "_id": "fld_nested",
                "parentId": "fld_users",
                "_type": "request_group",
                "name": "Admin",
                "metaSortKey": -50
            },
            {
                "_id": "req_create",
                "parentId": "fld_nested",
                "_type": "request",
                "name": "Create User",
                "method": "POST",
                "url": "{{base_url}}/users",
                "description": "Creates a user",
                "headers": [
                    { "name": "X-Custom", "value": "abc", "disabled": false },
                    { "name": "X-Disabled", "value": "skip", "disabled": true }
                ],
                "parameters": [
                    { "name": "notify", "value": "true", "disabled": false }
                ],
                "body": {
                    "mimeType": "application/json",
                    "text": "{\"name\":\"Alice\"}"
                },
                "preRequestScript": "console.log('pre');",
                "afterResponseScript": "console.log('post');"
            },
            {
                "_id": "req_gql",
                "parentId": "wrk_1",
                "_type": "request",
                "name": "GraphQL Query",
                "method": "POST",
                "url": "{{base_url}}/graphql",
                "body": {
                    "mimeType": "application/graphql",
                    "text": "{\"query\":\"query { me { id } }\",\"variables\":{\"id\":1}}"
                }
            },
            {
                "_id": "req_form",
                "parentId": "wrk_1",
                "_type": "request",
                "name": "Form Submit",
                "method": "POST",
                "url": "{{base_url}}/form",
                "body": {
                    "mimeType": "application/x-www-form-urlencoded",
                    "params": [
                        { "name": "grant_type", "value": "client_credentials" }
                    ]
                },
                "authentication": {
                    "type": "apikey",
                    "key": "X-API-Key",
                    "value": "k123",
                    "addTo": "header"
                }
            }
        ]
    }"#;

    assert!(is_insomnia_document(raw));
    let res = import_insomnia_with_envs(raw).expect("Insomnia v4 JSON import should succeed");
    assert_eq!(res.collection.name, "Payments API");
    assert_eq!(
        res.collection.variables.get("base_url").map(String::as_str),
        Some("https://api.example.com")
    );
    assert_eq!(
        res.collection.variables.get("api_version").map(String::as_str),
        Some("v1")
    );

    assert_eq!(res.environments.len(), 1);
    let prod = &res.environments[0];
    assert_eq!(prod.name, "Production");
    assert!(prod
        .variables
        .iter()
        .any(|v| v.key == "base_url" && v.value == "https://prod.example.com" && v.is_secret));
    assert!(prod
        .variables
        .iter()
        .any(|v| v.key == "api_version" && v.value == "v1"));

    assert_eq!(res.collection.folders.len(), 1);
    let users_folder = &res.collection.folders[0];
    assert_eq!(users_folder.name, "Users");
    assert!(matches!(users_folder.auth, AuthConfig::Bearer { ref token } if token == "{{token}}"));

    assert_eq!(users_folder.subfolders.len(), 1);
    let admin_folder = &users_folder.subfolders[0];
    assert_eq!(admin_folder.name, "Admin");
    assert_eq!(admin_folder.requests.len(), 1);

    let create_req = &admin_folder.requests[0];
    assert_eq!(create_req.name, "Create User");
    assert_eq!(create_req.method, HttpMethod::POST);
    assert_eq!(create_req.description.as_deref(), Some("Creates a user"));
    assert_eq!(create_req.headers.len(), 2);
    assert!(create_req.headers[0].enabled);
    assert!(!create_req.headers[1].enabled);
    assert_eq!(create_req.params.len(), 1);
    assert_eq!(create_req.scripts.pre_request, "console.log('pre');");
    assert_eq!(create_req.scripts.tests, "console.log('post');");
    assert!(matches!(create_req.body, BodyType::Json(ref s) if s.contains("Alice")));

    assert_eq!(res.collection.requests.len(), 2);
    let gql_req = &res.collection.requests[0];
    assert_eq!(gql_req.protocol, RequestProtocol::Graphql);
    assert!(matches!(gql_req.body, BodyType::GraphQL { ref query, .. } if query.contains("me { id }")));

    let form_req = &res.collection.requests[1];
    assert!(matches!(form_req.body, BodyType::FormUrlEncoded(ref items) if items.len() == 1));
    assert!(matches!(
        form_req.auth,
        AuthConfig::ApiKey {
            ref key,
            ref value,
            in_header: true
        } if key == "X-API-Key" && value == "k123"
    ));

    // Backwards-compatible wrapper
    let col_only = import_insomnia(raw).expect("import_insomnia wrapper should work");
    assert_eq!(col_only.name, "Payments API");
}

#[test]
fn test_insomnia_v5_yaml_import() {
    let raw = r#"
type: collection.insomnia.rest/5.0
name: V5 Service
collection:
  - name: Auth
    children:
      - name: Login
        url: https://auth.example.com/login
        method: POST
        body:
          mimeType: application/json
          text: '{"user":"demo"}'
        authentication:
          type: basic
          username: alice
          password: secret
        scripts:
          preRequest: "console.log('v5-pre')"
          afterResponse: "console.log('v5-post')"
  - name: Health
    url: https://auth.example.com/health
    method: GET
environments:
  name: Base Environment
  data:
    host: https://auth.example.com
  subEnvironments:
    - name: Staging
      data:
        host: https://staging.example.com
"#;

    assert!(is_insomnia_document(raw));
    let res = import_insomnia_with_envs(raw).expect("Insomnia v5 YAML import should succeed");
    assert_eq!(res.collection.name, "V5 Service");
    assert_eq!(
        res.collection.variables.get("host").map(String::as_str),
        Some("https://auth.example.com")
    );
    assert_eq!(res.environments.len(), 1);
    assert_eq!(res.environments[0].name, "Staging");

    assert_eq!(res.collection.folders.len(), 1);
    let login = &res.collection.folders[0].requests[0];
    assert_eq!(login.name, "Login");
    assert_eq!(login.method, HttpMethod::POST);
    assert!(matches!(
        login.auth,
        AuthConfig::Basic {
            ref username,
            ref password
        } if username == "alice" && password == "secret"
    ));
    assert_eq!(login.scripts.pre_request, "console.log('v5-pre')");
    assert_eq!(login.scripts.tests, "console.log('v5-post')");

    assert_eq!(res.collection.requests.len(), 1);
    assert_eq!(res.collection.requests[0].name, "Health");
}

#[test]
fn test_postman_edge_cases_port_string_request_and_inherited_scripts() {
    let raw = r#"{
        "info": {
            "name": "Postman Edge Cases",
            "schema": "https://schema.getpostman.com/json/collection/v2.1.0/collection.json"
        },
        "event": [
            {
                "listen": "prerequest",
                "script": { "exec": ["// col-pre"] }
            }
        ],
        "item": [
            {
                "name": "Folder A",
                "event": [
                    {
                        "listen": "test",
                        "script": { "exec": ["// folder-test"] }
                    }
                ],
                "item": [
                    {
                        "name": "Port URL",
                        "request": {
                            "method": "GET",
                            "url": {
                                "protocol": "http",
                                "host": ["localhost"],
                                "port": "8080",
                                "path": ["api", "v1"],
                                "query": [{ "key": "a", "value": "1" }]
                            }
                        },
                        "event": [
                            {
                                "listen": "prerequest",
                                "script": { "exec": ["// req-pre"] }
                            }
                        ]
                    }
                ]
            },
            {
                "name": "String Request",
                "request": "https://postman-echo.com/get"
            }
        ]
    }"#;

    let col = import_postman_collection(raw).expect("Postman collection should import");
    assert_eq!(col.folders.len(), 1);
    let port_req = &col.folders[0].requests[0];
    assert_eq!(port_req.url, "http://localhost:8080/api/v1?a=1");
    assert_eq!(port_req.scripts.pre_request, "// col-pre\n// req-pre");
    assert_eq!(port_req.scripts.tests, "// folder-test");

    assert_eq!(col.requests.len(), 1);
    assert_eq!(col.requests[0].url, "https://postman-echo.com/get");
    assert_eq!(col.requests[0].scripts.pre_request, "// col-pre");

    let env_res = import_postman_collection_with_envs(
        r#"{"name":"Dev","_postman_variable_scope":"environment","values":[{"key":"k","value":"v"}]}"#,
    )
    .expect("Postman env should import");
    assert!(env_res.collection.is_none());
    assert_eq!(env_res.environments.len(), 1);
    assert_eq!(env_res.environments[0].name, "Dev");
}
