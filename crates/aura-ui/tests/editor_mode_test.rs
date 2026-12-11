#[test]
fn test_editor_language_detection() {
    let content_type = "application/json";
    let is_json = content_type.contains("json");
    assert!(is_json);

    let xml_type = "application/xml";
    let is_xml = xml_type.contains("xml");
    assert!(is_xml);

    let js_type = "application/javascript";
    let is_js = js_type.contains("javascript") || js_type.contains("js");
    assert!(is_js);
}

#[test]
fn test_editor_types_available() {
    use gpui_kit::component::input::{Editor, EditorState};
    let editor_name = std::any::type_name::<Editor>();
    let state_name = std::any::type_name::<EditorState>();
    assert!(editor_name.contains("Editor"));
    assert!(state_name.contains("state") || state_name.contains("Editor"));
}

#[test]
fn test_editor_language_for_input_keys() {
    use aura_ui::input_registry::InputKey;

    assert_eq!(
        InputKey::PreRequestScript.editor_language(),
        Some("javascript")
    );
    assert_eq!(
        InputKey::PostResponseScript.editor_language(),
        Some("javascript")
    );
    assert_eq!(InputKey::TestScript.editor_language(), Some("javascript"));
    assert_eq!(InputKey::SpecText.editor_language(), Some("toml"));
    assert_eq!(InputKey::Url.editor_language(), None);
}

#[test]
fn test_js_completion_includes_aura_variables_response_and_bdd() {
    use aura_ui::editor_support::{
        collect_completion_items, extract_completion_prefix, CompletionLanguage, EditorContextData,
    };
    use gpui_kit::component::input::Rope;

    let ctx = EditorContextData {
        variables: vec![
            ("auth_token".into(), "secret".into(), true),
            ("disabled_var".into(), "skip".into(), false),
        ],
        query_params: vec![("page".into(), "1".into(), true)],
        headers: vec![],
        graphql_schema: None,
        ..Default::default()
    };

    let post_items = collect_completion_items(
        CompletionLanguage::JavaScript {
            include_response: true,
        },
        "response.",
        &ctx,
    );
    assert!(post_items.iter().any(|i| i.label == "response.status"));
    assert!(post_items.iter().any(|i| i.label == "response.json()"));

    let pre_items = collect_completion_items(
        CompletionLanguage::JavaScript {
            include_response: true,
        },
        "auth_token",
        &ctx,
    );
    assert!(pre_items
        .iter()
        .any(|i| i.label == "aura.variables.get(\"auth_token\")"));
    assert!(!pre_items.iter().any(|i| i.label.contains("disabled_var")));

    let pre_no_resp = collect_completion_items(
        CompletionLanguage::JavaScript {
            include_response: false,
        },
        "response.",
        &ctx,
    );
    assert!(!pre_no_resp.iter().any(|i| i.label == "response.status"));

    let rope = Rope::from("const x = aura.var");
    assert_eq!(extract_completion_prefix(&rope, rope.len()), "aura.var");
}

#[test]
fn test_spec_completion_includes_sections_and_template_variables() {
    use aura_ui::editor_support::{
        collect_completion_items, CompletionLanguage, EditorContextData,
    };

    let ctx = EditorContextData {
        variables: vec![("base_url".into(), "https://api.example.com".into(), true)],
        query_params: vec![],
        headers: vec![],
        graphql_schema: None,
        ..Default::default()
    };

    let items = collect_completion_items(CompletionLanguage::TomlSpec, "{{", &ctx);
    assert!(items.iter().any(|i| i.label == "{{base_url}}"));
    assert!(items.iter().any(|i| i.label == "{{$uuid}}"));

    let sections = collect_completion_items(CompletionLanguage::TomlSpec, "[set", &ctx);
    assert!(sections.iter().any(|i| i.label == "[settings]"));
}

#[test]
fn mock_route_param_extraction_parses_colon_and_brace_params() {
    use aura_ui::editor_support::extract_mock_route_params;
    let params = extract_mock_route_params("/api/users/:id/posts/{postId}/:id");
    assert_eq!(params, vec!["id".to_string(), "postId".to_string()]);
}

#[test]
fn mock_template_completion_suggests_fakers_route_params_and_dataset_fields() {
    use aura_ui::editor_support::{
        collect_completion_items, CompletionLanguage, EditorContextData,
    };

    let ctx = EditorContextData {
        variables: vec![("env_token".into(), "abc".into(), true)],
        mock_route_params: vec!["userId".into()],
        mock_dataset_fields: vec!["email".into(), "role".into()],
        ..Default::default()
    };

    let items = collect_completion_items(CompletionLanguage::MockTemplate, "{{", &ctx);
    assert!(items.iter().any(|i| i.label == "{{$faker.person.firstName}}"));
    assert!(items.iter().any(|i| i.label == "{{req.params.userId}}"));
    assert!(items.iter().any(|i| i.label == "{{data.email}}"));
    assert!(items.iter().any(|i| i.label == "{{env_token}}"));

    let faker_items = collect_completion_items(CompletionLanguage::MockTemplate, "$faker.int", &ctx);
    assert!(faker_items.iter().any(|i| i.label == "{{$faker.internet.email}}"));

    let plain_items = collect_completion_items(CompletionLanguage::MockTemplate, "username", &ctx);
    assert!(plain_items.is_empty());
}

#[test]
fn mock_script_completion_suggests_req_dataset_respond_and_excludes_response_obj() {
    use aura_ui::editor_support::{
        collect_completion_items, CompletionLanguage, EditorContextData,
    };

    let ctx = EditorContextData {
        variables: vec![("api_key".into(), "123".into(), true)],
        mock_route_params: vec!["id".into()],
        mock_dataset_fields: vec!["name".into()],
        ..Default::default()
    };

    let req_items = collect_completion_items(CompletionLanguage::MockScript, "req.", &ctx);
    assert!(req_items.iter().any(|i| i.label == "req.method"));
    assert!(req_items.iter().any(|i| i.label == "req.json()"));
    assert!(req_items.iter().any(|i| i.label == "req.params.id"));

    let ds_items = collect_completion_items(CompletionLanguage::MockScript, "dataset", &ctx);
    assert!(ds_items.iter().any(|i| i.label == "dataset"));
    assert!(ds_items.iter().any(|i| i.label == "dataset[0].name"));

    let all_items = collect_completion_items(CompletionLanguage::MockScript, "", &ctx);
    assert!(all_items.iter().any(|i| i.label == "respond"));
    assert!(all_items.iter().any(|i| i.label == "aura.variables.get(\"api_key\")"));
    assert!(!all_items.iter().any(|i| i.label.starts_with("aura.response.")));
}

#[test]
fn dataset_preview_extracts_row_count_and_sorted_columns() {
    let rows = vec![
        serde_json::json!({ "id": 1, "name": "Alice", "email": "alice@example.com" }),
        serde_json::json!({ "id": 2, "name": "Bob", "role": "admin" }),
    ];
    let preview = aura_mock::preview_dataset_rows(&rows);
    assert_eq!(preview.row_count, 2);
    assert_eq!(preview.columns, vec!["email", "id", "name", "role"]);
    assert!(preview.sample_row_json.as_deref().unwrap_or("").contains("Alice"));
}
