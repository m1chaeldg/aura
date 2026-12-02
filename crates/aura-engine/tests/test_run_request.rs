use aura_core::model::{AuraRequest, AuthConfig, HeaderItem, HttpMethod, ParamItem};
use aura_core::templating::{extract_template_keys, TemplateContext};
use aura_engine::{execute_request_with_options, ExecutionOptions, RunnableRequestEntry};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

async fn spawn_test_server(
) -> (
    std::net::SocketAddr,
    tokio::sync::oneshot::Sender<()>,
    tokio::task::JoinHandle<()>,
) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let (shutdown_tx, mut shutdown_rx) = tokio::sync::oneshot::channel::<()>();

    let handle = tokio::spawn(async move {
        loop {
            tokio::select! {
                _ = &mut shutdown_rx => break,
                accept_res = listener.accept() => {
                    let Ok((mut stream, _)) = accept_res else { break };
                    tokio::spawn(async move {
                        let mut buf = vec![0u8; 4096];
                        let n = stream.read(&mut buf).await.unwrap_or(0);
                        let req_text = String::from_utf8_lossy(&buf[..n]);
                        let first_line = req_text.lines().next().unwrap_or("");
                        let (status_line, body) = if first_line.starts_with("POST /token") {
                            ("HTTP/1.1 200 OK", r#"{"access_token":"secret_token_xyz"}"#.to_string())
                        } else if first_line.starts_with("GET /data") {
                            let has_auth = req_text
                                .lines()
                                .any(|l| l.to_ascii_lowercase().starts_with("x-api-token:") && l.contains("secret_token_xyz"));
                            if has_auth {
                                ("HTTP/1.1 200 OK", r#"{"ok":true}"#.to_string())
                            } else {
                                ("HTTP/1.1 401 Unauthorized", r#"{"ok":false}"#.to_string())
                            }
                        } else {
                            ("HTTP/1.1 404 Not Found", r#"{"error":"not found"}"#.to_string())
                        };
                        let resp = format!(
                            "{status_line}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                            body.len(),
                            body
                        );
                        let _ = stream.write_all(resp.as_bytes()).await;
                    });
                }
            }
        }
    });

    (addr, shutdown_tx, handle)
}

#[tokio::test]
async fn test_aura_run_request_end_to_end_and_recursion_guard() {
    let (addr, shutdown_tx, handle) = spawn_test_server().await;

    let mut token_req = AuraRequest::new("Get Token", HttpMethod::POST, format!("http://{addr}/token"));
    token_req.scripts.post_response = r#"
        const data = response.json();
        aura.variables.set("api_token", data.access_token);
    "#
    .to_string();

    let mut data_req = AuraRequest::new("Get Data", HttpMethod::GET, format!("http://{addr}/data"));
    data_req.auth = AuthConfig::None;
    data_req.headers.push(HeaderItem {
        key: "X-Api-Token".to_string(),
        value: "{{api_token}}".to_string(),
        enabled: true,
        description: None,
    });
    data_req.scripts.pre_request = r#"
        const authRes = await aura.runRequest("Auth/Get Token");
        if (authRes.status !== 200) {
            throw new Error("Expected 200 from Auth/Get Token");
        }
    "#
    .to_string();

    let options = ExecutionOptions {
        runnable_requests: vec![RunnableRequestEntry {
            id: token_req.id.clone(),
            name: token_req.name.clone(),
            path: "Auth/Get Token".to_string(),
            request: token_req,
        }],
        ..Default::default()
    };

    let resp = execute_request_with_options(&mut data_req, &TemplateContext::default(), &options)
        .await
        .expect("data_req should succeed");
    assert_eq!(resp.status, 200);
    assert!(resp.body.contains(r#""ok":true"#));

    // Recursion guard test
    let mut self_req = AuraRequest::new("SelfLoop", HttpMethod::GET, format!("http://{addr}/data"));
    self_req.scripts.pre_request = r#"await aura.runRequest("SelfLoop");"#.to_string();
    let loop_options = ExecutionOptions {
        runnable_requests: vec![RunnableRequestEntry {
            id: self_req.id.clone(),
            name: self_req.name.clone(),
            path: "SelfLoop".to_string(),
            request: self_req.clone(),
        }],
        ..Default::default()
    };
    let loop_resp =
        execute_request_with_options(&mut self_req, &TemplateContext::default(), &loop_options)
            .await
            .expect("returns pre-script error response");
    assert!(
        !loop_resp.script_errors.is_empty(),
        "expected recursion depth error in script_errors"
    );
    assert!(loop_resp.script_errors[0]
        .message
        .contains("maximum recursion depth"));

    let _ = shutdown_tx.send(());
    let _ = handle.await;
}

#[test]
fn test_extract_template_keys_supports_aws_creds_uri() {
    let keys = extract_template_keys("Key={{aws-creds://dev@access_key_id}}&Reg={{aws-creds://region}}");
    assert_eq!(
        keys,
        vec![
            "aws-creds://dev@access_key_id".to_string(),
            "aws-creds://region".to_string()
        ]
    );

    let mut req = AuraRequest::new("NoneAuthAws", HttpMethod::GET, "https://example.com");
    req.auth = AuthConfig::None;
    req.params.push(ParamItem {
        key: "X-Amz-Security-Token".to_string(),
        value: "{{aws-creds://dev@session_token}}".to_string(),
        enabled: true,
        description: None,
    });
    assert_eq!(req.auth, AuthConfig::None);
}
