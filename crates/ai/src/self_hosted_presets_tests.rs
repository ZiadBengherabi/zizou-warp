use super::*;

#[test]
fn open_webui_appends_api_v1_to_bare_host() {
    assert_eq!(
        SelfHostedPreset::OpenWebUi.normalize_base_url("https://ai.etna.io"),
        "https://ai.etna.io/api/v1"
    );
}
#[test]
fn open_webui_rewrites_v1_to_api_v1() {
    assert_eq!(
        SelfHostedPreset::OpenWebUi.normalize_base_url("https://ai.etna.io/v1"),
        "https://ai.etna.io/api/v1"
    );
}
#[test]
fn open_webui_completes_api_to_api_v1() {
    assert_eq!(
        SelfHostedPreset::OpenWebUi.normalize_base_url("https://ai.etna.io/api/"),
        "https://ai.etna.io/api/v1"
    );
}
#[test]
fn open_webui_keeps_correct_url() {
    assert_eq!(
        SelfHostedPreset::OpenWebUi.normalize_base_url("https://ai.etna.io/api/v1"),
        "https://ai.etna.io/api/v1"
    );
}
#[test]
fn ollama_appends_v1_and_trims_whitespace_and_slash() {
    assert_eq!(
        SelfHostedPreset::Ollama.normalize_base_url("  https://o.example.com/ "),
        "https://o.example.com/v1"
    );
}
#[test]
fn litellm_keeps_existing_v1() {
    assert_eq!(
        SelfHostedPreset::LiteLlm.normalize_base_url("https://l.example.com/v1"),
        "https://l.example.com/v1"
    );
}
#[test]
fn preserves_reverse_proxy_prefix() {
    assert_eq!(
        SelfHostedPreset::Ollama.normalize_base_url("https://example.com/ollama"),
        "https://example.com/ollama/v1"
    );
}
#[test]
fn custom_only_trims() {
    assert_eq!(
        SelfHostedPreset::Custom.normalize_base_url(" https://x.io/foo/ "),
        "https://x.io/foo"
    );
}
#[test]
fn unparseable_input_is_returned_trimmed() {
    assert_eq!(
        SelfHostedPreset::OpenWebUi.normalize_base_url(" not a url "),
        "not a url"
    );
}
#[test]
fn only_ollama_skips_api_key() {
    assert!(!SelfHostedPreset::Ollama.requires_api_key());
    assert_eq!(SelfHostedPreset::Ollama.default_api_key(), Some("ollama"));
    assert!(SelfHostedPreset::OpenWebUi.requires_api_key());
    assert!(SelfHostedPreset::LiteLlm.requires_api_key());
}

#[test]
fn parses_openai_models_list() {
    let body = r#"{"object":"list","data":[{"id":"llama3.1:8b","object":"model","owned_by":"ollama"},{"id":"qwen2.5"}]}"#;
    assert_eq!(
        parse_models_response(body).unwrap(),
        vec!["llama3.1:8b", "qwen2.5"]
    );
}
#[test]
fn empty_data_is_ok_and_empty() {
    assert_eq!(
        parse_models_response(r#"{"data":[]}"#).unwrap(),
        Vec::<String>::new()
    );
}
#[test]
fn non_json_is_invalid_response() {
    assert!(matches!(
        parse_models_response("<html>"),
        Err(ModelDiscoveryError::InvalidResponse)
    ));
}
#[test]
fn status_mapping() {
    assert!(classify_status(200).is_none());
    assert!(matches!(
        classify_status(401),
        Some(ModelDiscoveryError::Unauthorized)
    ));
    assert!(matches!(
        classify_status(403),
        Some(ModelDiscoveryError::Unauthorized)
    ));
    assert!(matches!(
        classify_status(404),
        Some(ModelDiscoveryError::WrongApiPath)
    ));
    assert!(matches!(
        classify_status(405),
        Some(ModelDiscoveryError::WrongApiPath)
    ));
    assert!(matches!(
        classify_status(500),
        Some(ModelDiscoveryError::Http(500))
    ));
}
#[test]
fn wrong_api_path_message_mentions_base_url() {
    assert!(
        ModelDiscoveryError::WrongApiPath
            .user_message()
            .contains("base URL")
    );
}
#[test]
fn parsed_models_are_sorted_and_deduped() {
    let body = r#"{"data":[{"id":"b"},{"id":"a"},{"id":"b"}]}"#;
    assert_eq!(parse_models_response(body).unwrap(), vec!["a", "b"]);
}

#[test]
fn only_custom_preset_leaves_schema_untouched() {
    for preset in SelfHostedPreset::ALL {
        let expected = match preset {
            SelfHostedPreset::Custom => None,
            SelfHostedPreset::OpenWebUi | SelfHostedPreset::Ollama | SelfHostedPreset::LiteLlm => {
                Some(CustomEndpointSchema::OpenaiChatCompletions)
            }
        };
        assert_eq!(preset.schema(), expected);
    }
}
