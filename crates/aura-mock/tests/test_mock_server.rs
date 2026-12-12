use aura_core::mock::{
    MatchOperator, MockBodyMatcher, MockDatasetConfig, MockDatasetSource, MockHeaderMatcher,
    MockPathMatcher, MockQueryMatcher, MockRequestRule, MockResponseMode, MockResponseSpec,
    MockRouteRule, MockServerConfigFile, MockUnmatchedPolicy,
};
use aura_mock::MockServer;
use std::collections::HashMap;

#[tokio::test]
async fn test_mock_server_rules_templates_crud_script_and_passthrough() {
    // 1. Start an upstream server for proxy passthrough testing
    let mut upstream_cfg = MockServerConfigFile {
        port: 0,
        ..Default::default()
    };
    upstream_cfg.routes.push(MockRouteRule::simple(
        "GET",
        "/upstream-ping",
        200,
        r#"{"upstream":true}"#,
    ));
    let upstream = MockServer::from_config(upstream_cfg).start().await.unwrap();
    let upstream_url = format!("http://{}", upstream.listen_addr);

    // 2. Build main mock server config
    let mut cfg = MockServerConfigFile {
        port: 0,
        max_body_bytes: 2048,
        unmatched: MockUnmatchedPolicy::ProxyPassthrough {
            target_base_url: upstream_url,
        },
        ..Default::default()
    };

    // Dataset with stateful CRUD
    cfg.datasets.push(MockDatasetConfig {
        name: "users".to_string(),
        source: MockDatasetSource::InlineJson {
            rows: vec![serde_json::json!({"id": "1", "name": "Alice"})],
            stateful_crud: true,
            id_field: "id".to_string(),
        },
    });

    // Template + faker + path param + header rule
    let mut tpl_rule = MockRouteRule::simple("GET", "/greet/:name", 200, "");
    tpl_rule.rule.headers.push(MockHeaderMatcher {
        name: "X-Env".to_string(),
        operator: MatchOperator::Equals,
        value: "dev".to_string(),
    });
    tpl_rule.rule.query.push(MockQueryMatcher {
        name: "lang".to_string(),
        operator: MatchOperator::Equals,
        value: "en".to_string(),
    });
    tpl_rule.response = MockResponseSpec {
        mode: MockResponseMode::Template,
        status: 200,
        headers: HashMap::from([("X-Mock-User".to_string(), "{{req.params.name}}".to_string())]),
        body: r#"{"hello":"{{req.params.name}}","lang":"{{req.query.lang}}","id":"{{$uuid}}"}"#
            .to_string(),
        ..Default::default()
    };
    cfg.routes.push(tpl_rule);

    // Stateful CRUD routes backed by "users" dataset
    for (method, path) in [
        ("GET", "/api/users"),
        ("GET", "/api/users/:id"),
        ("POST", "/api/users"),
        ("PATCH", "/api/users/:id"),
        ("DELETE", "/api/users/:id"),
    ] {
        let mut r = MockRouteRule::simple(method, path, 200, "");
        r.response.mode = MockResponseMode::Dataset;
        r.response.dataset_name = Some("users".to_string());
        cfg.routes.push(r);
    }

    // deno_core JS Script route with JSONPath body matcher
    let mut script_rule = MockRouteRule {
        id: "script-calc".to_string(),
        name: "Script Calc".to_string(),
        enabled: true,
        priority: 10,
        stop_processing: true,
        rule: MockRequestRule {
            methods: vec!["POST".to_string()],
            path: MockPathMatcher::Exact("/calc".to_string()),
            query: vec![],
            headers: vec![],
            body: Some(MockBodyMatcher::JsonPath {
                path: "$.op".to_string(),
                operator: MatchOperator::Equals,
                value: "double".to_string(),
            }),
            when: None,
        },
        response: MockResponseSpec {
            mode: MockResponseMode::Script,
            status: 200,
            headers: HashMap::new(),
            body: String::new(),
            script: r#"
                const payload = req.json();
                return {
                    status: 200,
                    headers: { "X-Engine": "deno_core" },
                    body: { result: payload.value * 2 }
                };
            "#
            .to_string(),
            dataset_name: None,
            file_path: None,
            delay_ms: None,
        },
    };
    cfg.routes.push(script_rule.clone());
    // Ensure unused mut warning isn't triggered
    script_rule.priority = 10;

    let handle = MockServer::from_config(cfg).start().await.unwrap();
    let base = format!("http://{}", handle.listen_addr);
    let client = reqwest::Client::new();

    // Test Template + Faker + Header/Query match
    let r1 = client
        .get(format!("{base}/greet/bob?lang=en"))
        .header("X-Env", "dev")
        .send()
        .await
        .unwrap();
    assert_eq!(r1.status(), 200);
    assert_eq!(r1.headers().get("x-mock-user").unwrap(), "bob");
    let j1: serde_json::Value = r1.json().await.unwrap();
    assert_eq!(j1["hello"], "bob");
    assert_eq!(j1["lang"], "en");
    assert!(!j1["id"].as_str().unwrap().is_empty());

    // Test Stateful CRUD (POST -> GET -> PATCH -> DELETE)
    let created: serde_json::Value = client
        .post(format!("{base}/api/users"))
        .body(r#"{"id":"2","name":"Bob"}"#)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(created["name"], "Bob");

    let fetched: serde_json::Value = client
        .get(format!("{base}/api/users/2"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(fetched["name"], "Bob");

    let updated: serde_json::Value = client
        .patch(format!("{base}/api/users/2"))
        .body(r#"{"name":"Bobby"}"#)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(updated["name"], "Bobby");

    let del = client
        .delete(format!("{base}/api/users/2"))
        .send()
        .await
        .unwrap();
    assert_eq!(del.status(), 200);

    // Test deno_core Script + JSONPath body matcher
    let calc_resp = client
        .post(format!("{base}/calc"))
        .body(r#"{"op":"double","value":21}"#)
        .send()
        .await
        .unwrap();
    assert_eq!(calc_resp.status(), 200);
    assert_eq!(calc_resp.headers().get("x-engine").unwrap(), "deno_core");
    let calc_json: serde_json::Value = calc_resp.json().await.unwrap();
    assert_eq!(calc_json["result"], 42);

    // Test ProxyPassthrough on unmatched route
    let up_resp: serde_json::Value = client
        .get(format!("{base}/upstream-ping"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(up_resp["upstream"], true);

    // Test max_body_bytes 413 enforcement
    let oversized = "x".repeat(4096);
    let big_resp = client
        .post(format!("{base}/api/users"))
        .body(oversized)
        .send()
        .await
        .unwrap();
    assert_eq!(big_resp.status(), 413);

    // Verify hit logs recorded
    assert!(!handle.hit_logs().is_empty());

    handle.stop();
    upstream.stop();
}

#[tokio::test]
async fn test_when_then_cors_health_and_hot_reload() {
    use aura_core::mock::{
        ConditionCombinator, ConditionTarget, MatchOperator, MockCondition, MockConditionGroup,
        MockConditionNode,
    };

    let mut cfg = MockServerConfigFile {
        port: 0,
        cors_preflight: true,
        ..Default::default()
    };

    let mut mw = MockRouteRule::simple("*", "/**", 200, "");
    mw.name = "Trace Header Middleware".to_string();
    mw.stop_processing = false;
    mw.response
        .headers
        .insert("X-Mock-Middleware".to_string(), "active".to_string());
    cfg.routes.push(mw);

    let mut vip = MockRouteRule::simple("GET", "/orders/:id", 200, r#"{"tier":"vip"}"#);
    vip.name = "VIP Orders".to_string();
    vip.rule.when = Some(MockConditionGroup {
        combinator: ConditionCombinator::Any,
        negate: false,
        conditions: vec![
            MockConditionNode::Leaf(MockCondition {
                target: ConditionTarget::Header,
                property: "X-Tier".to_string(),
                operator: MatchOperator::Equals,
                value: "vip".to_string(),
                case_sensitive: false,
            }),
            MockConditionNode::Leaf(MockCondition {
                target: ConditionTarget::Query,
                property: "vip".to_string(),
                operator: MatchOperator::Equals,
                value: "1".to_string(),
                case_sensitive: false,
            }),
        ],
    });
    cfg.routes.push(vip);
    cfg.routes
        .push(MockRouteRule::simple("GET", "/orders/:id", 200, r#"{"tier":"standard"}"#));

    let handle = MockServer::from_config(cfg.clone()).start().await.unwrap();
    let base = format!("http://{}", handle.listen_addr);
    let client = reqwest::Client::new();

    // CORS preflight
    let preflight = client
        .request(reqwest::Method::OPTIONS, format!("{base}/orders/1"))
        .send()
        .await
        .unwrap();
    assert_eq!(preflight.status(), 204);
    assert_eq!(
        preflight.headers().get("access-control-allow-origin").unwrap(),
        "*"
    );

    // Middleware + VIP When/Then
    let vip_resp = client
        .get(format!("{base}/orders/99?vip=1"))
        .send()
        .await
        .unwrap();
    assert_eq!(vip_resp.status(), 200);
    assert_eq!(vip_resp.headers().get("x-mock-middleware").unwrap(), "active");
    let vip_json: serde_json::Value = vip_resp.json().await.unwrap();
    assert_eq!(vip_json["tier"], "vip");

    // Health & Logs endpoints
    let health: serde_json::Value = client
        .get(format!("{base}/_mock/health"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(health["status"], "ok");

    let logs: serde_json::Value = client
        .get(format!("{base}/_mock/logs"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(logs.as_array().unwrap().len() >= 2);

    // Hot-reload via replace_config
    let mut updated_cfg = MockServerConfigFile::default();
    updated_cfg
        .routes
        .push(MockRouteRule::simple("GET", "/reloaded", 202, "fresh"));
    handle.replace_config(&updated_cfg).unwrap();

    let rel_resp = client.get(format!("{base}/reloaded")).send().await.unwrap();
    assert_eq!(rel_resp.status(), 202);
    assert_eq!(rel_resp.text().await.unwrap(), "fresh");

    handle.stop();
}

#[tokio::test]
async fn test_file_binary_response() {
    let dir = std::env::temp_dir().join(format!("aura-mock-file-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let bin_path = dir.join("sample.png");
    let raw_bytes: Vec<u8> = vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0xFF];
    std::fs::write(&bin_path, &raw_bytes).unwrap();

    let mut cfg = MockServerConfigFile {
        port: 0,
        ..Default::default()
    };

    let mut bin_rule = MockRouteRule::simple("GET", "/assets/sample.png", 200, "");
    bin_rule.response.mode = MockResponseMode::File;
    bin_rule.response.file_path = Some(bin_path.to_string_lossy().to_string());
    cfg.routes.push(bin_rule);

    let mut missing_rule = MockRouteRule::simple("GET", "/assets/missing.bin", 200, "");
    missing_rule.response.mode = MockResponseMode::File;
    missing_rule.response.file_path =
        Some(dir.join("does-not-exist.bin").to_string_lossy().to_string());
    cfg.routes.push(missing_rule);

    let handle = MockServer::from_config(cfg).start().await.unwrap();
    let base = format!("http://{}", handle.listen_addr);
    let client = reqwest::Client::new();

    let resp = client
        .get(format!("{base}/assets/sample.png"))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    assert_eq!(
        resp.headers()
            .get("content-type")
            .unwrap()
            .to_str()
            .unwrap(),
        "image/png"
    );
    let body_bytes = resp.bytes().await.unwrap();
    assert_eq!(body_bytes.as_ref(), raw_bytes.as_slice());

    let err_resp = client
        .get(format!("{base}/assets/missing.bin"))
        .send()
        .await
        .unwrap();
    assert_eq!(err_resp.status(), 500);

    handle.stop();
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn test_sample_postman_and_standard_echo_rules() {
    let mut cfg = MockServerConfigFile {
        port: 0,
        ..Default::default()
    };
    cfg.routes.push(MockRouteRule::sample_postman_echo());
    cfg.routes.push(MockRouteRule::sample_standard_echo());

    let handle = MockServer::from_config(cfg).start().await.unwrap();
    let base = format!("http://{}", handle.listen_addr);
    let client = reqwest::Client::new();

    // 1. Postman-style full JSON echo
    let echo_resp = client
        .post(format!("{base}/echo/v1/items?page=2&sort=asc"))
        .header("Authorization", "Bearer secret-token")
        .header("X-Custom-Header", "aura-test")
        .header("Content-Type", "application/json")
        .body(r#"{"hello":"world"}"#)
        .send()
        .await
        .unwrap();
    assert_eq!(echo_resp.status(), 200);
    let echo_json: serde_json::Value = echo_resp.json().await.unwrap();
    assert_eq!(echo_json["method"], "POST");
    assert_eq!(echo_json["path"], "/echo/v1/items");
    assert_eq!(echo_json["args"]["page"], "2");
    assert_eq!(echo_json["args"]["sort"], "asc");
    assert_eq!(echo_json["headers"]["x-custom-header"], "aura-test");
    assert_eq!(echo_json["auth"]["scheme"], "Bearer");
    assert_eq!(echo_json["auth"]["present"], true);
    assert_eq!(echo_json["json"]["hello"], "world");
    assert_eq!(echo_json["data"], r#"{"hello":"world"}"#);
    assert!(echo_json["url"]
        .as_str()
        .unwrap()
        .contains("/echo/v1/items?page=2&sort=asc"));

    // 2. Standard echo (body only, preserving Content-Type)
    let raw_resp = client
        .put(format!("{base}/echo-body/ping"))
        .header("Content-Type", "text/plain")
        .body("plain-echo-payload")
        .send()
        .await
        .unwrap();
    assert_eq!(raw_resp.status(), 200);
    assert_eq!(
        raw_resp.headers().get("content-type").unwrap(),
        "text/plain"
    );
    let raw_text = raw_resp.text().await.unwrap();
    assert_eq!(raw_text, "plain-echo-payload");

    handle.stop();
}

#[tokio::test]
async fn test_mock_built_in_examples_pack() {
    use aura_core::mock::{
        MockDatasetConfig, MockRouteRule, MockServerConfigFile, SAMPLE_PNG_BYTES,
        SAMPLE_PRODUCTS_CSV,
    };

    let tmp_dir = std::env::temp_dir().join(format!("aura_mock_examples_{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&tmp_dir).unwrap();
    let csv_path = tmp_dir.join("sample-products.csv");
    let png_path = tmp_dir.join("sample-avatar.png");
    std::fs::write(&csv_path, SAMPLE_PRODUCTS_CSV).unwrap();
    std::fs::write(&png_path, SAMPLE_PNG_BYTES).unwrap();

    let mut cfg = MockServerConfigFile {
        port: 0,
        datasets: vec![
            MockDatasetConfig::sample_users_inline(),
            MockDatasetConfig::sample_products_file(csv_path.to_string_lossy().to_string()),
        ],
        routes: vec![
            MockRouteRule::sample_template(),
            MockRouteRule::sample_faker(),
            MockRouteRule::sample_dataset_crud_collection(),
            MockRouteRule::sample_dataset_crud_item(),
            MockRouteRule::sample_dataset_file_round_robin(),
            MockRouteRule::sample_script_logic(),
            MockRouteRule::sample_binary_file(png_path.to_string_lossy().to_string()),
        ],
        ..Default::default()
    };
    cfg.cors_preflight = true;

    let handle = MockServer::from_config(cfg).start().await.unwrap();
    let base = format!("http://{}", handle.listen_addr);
    let client = reqwest::Client::new();

    // 1. Template example
    let tpl_resp = client
        .post(format!("{base}/api/template/42?filter=active"))
        .header("User-Agent", "AuraTest/1.0")
        .body("hello-template")
        .send()
        .await
        .unwrap();
    assert_eq!(tpl_resp.status(), 200);
    assert_eq!(tpl_resp.headers().get("x-request-method").unwrap(), "POST");
    let tpl_json: serde_json::Value = tpl_resp.json().await.unwrap();
    assert_eq!(tpl_json["method"], "POST");
    assert_eq!(tpl_json["routeParamId"], "42");
    assert_eq!(tpl_json["queryFilter"], "active");
    assert_eq!(tpl_json["userAgent"], "AuraTest/1.0");
    assert_eq!(tpl_json["bodyReceived"], "hello-template");

    // 2. Faker example
    let faker_json: serde_json::Value = client
        .get(format!("{base}/api/faker/profile"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(!faker_json["id"].as_str().unwrap().contains("{{$"));
    assert!(!faker_json["email"].as_str().unwrap().contains("{{$"));
    assert!(faker_json["email"].as_str().unwrap().contains('@'));

    // 3. User Dataset: Stateful CRUD (InlineJson)
    let users_list: serde_json::Value = client
        .get(format!("{base}/api/users"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(users_list.as_array().unwrap().len(), 3);

    let created_resp = client
        .post(format!("{base}/api/users"))
        .body(r#"{"id":"4","name":"Dan Lee","email":"dan@example.com","role":"user"}"#)
        .send()
        .await
        .unwrap();
    assert_eq!(created_resp.status(), 201);

    let get_4: serde_json::Value = client
        .get(format!("{base}/api/users/4"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(get_4["name"], "Dan Lee");

    let patch_4 = client
        .patch(format!("{base}/api/users/4"))
        .body(r#"{"role":"admin"}"#)
        .send()
        .await
        .unwrap();
    assert_eq!(patch_4.status(), 200);
    let patch_json: serde_json::Value = patch_4.json().await.unwrap();
    assert_eq!(patch_json["role"], "admin");

    let del_4 = client
        .delete(format!("{base}/api/users/4"))
        .send()
        .await
        .unwrap();
    assert_eq!(del_4.status(), 200);

    let get_4_after = client
        .get(format!("{base}/api/users/4"))
        .send()
        .await
        .unwrap();
    assert_eq!(get_4_after.status(), 404);

    // 4. User Dataset: CSV Round-Robin
    let prod_1: serde_json::Value = client
        .get(format!("{base}/api/products/next"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(prod_1["sku"], "SKU-101");
    let prod_2: serde_json::Value = client
        .get(format!("{base}/api/products/next"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(prod_2["sku"], "SKU-102");

    // 5. JS Script (Conditional Logic)
    let bad_order = client
        .post(format!("{base}/api/script/orders"))
        .body(r#"{"item":"","quantity":0}"#)
        .send()
        .await
        .unwrap();
    assert_eq!(bad_order.status(), 422);

    let good_order = client
        .post(format!("{base}/api/script/orders"))
        .body(r#"{"item":"Keyboard","quantity":2,"unitPrice":149.0}"#)
        .send()
        .await
        .unwrap();
    assert_eq!(good_order.status(), 201);
    assert_eq!(good_order.headers().get("x-mock-engine").unwrap(), "deno_core");
    let order_json: serde_json::Value = good_order.json().await.unwrap();
    assert_eq!(order_json["subtotal"], 298.0);
    assert_eq!(order_json["status"], "accepted");

    // 6. Binary File (PNG)
    let png_resp = client
        .get(format!("{base}/assets/avatar.png"))
        .send()
        .await
        .unwrap();
    assert_eq!(png_resp.status(), 200);
    assert_eq!(png_resp.headers().get("content-type").unwrap(), "image/png");
    let bytes = png_resp.bytes().await.unwrap();
    assert_eq!(bytes.as_ref(), SAMPLE_PNG_BYTES);

    handle.stop();
    let _ = std::fs::remove_dir_all(&tmp_dir);
}
