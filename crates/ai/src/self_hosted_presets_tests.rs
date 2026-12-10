use super::*;

#[test]
fn open_webui_appends_api_v1_to_bare_host() {
    assert_eq!(SelfHostedPreset::OpenWebUi.normalize_base_url("https://ai.etna.io"), "https://ai.etna.io/api/v1");
}
#[test]
fn open_webui_rewrites_v1_to_api_v1() {
    assert_eq!(SelfHostedPreset::OpenWebUi.normalize_base_url("https://ai.etna.io/v1"), "https://ai.etna.io/api/v1");
}
#[test]
fn open_webui_completes_api_to_api_v1() {
    assert_eq!(SelfHostedPreset::OpenWebUi.normalize_base_url("https://ai.etna.io/api/"), "https://ai.etna.io/api/v1");
}
#[test]
fn open_webui_keeps_correct_url() {
    assert_eq!(SelfHostedPreset::OpenWebUi.normalize_base_url("https://ai.etna.io/api/v1"), "https://ai.etna.io/api/v1");
}
#[test]
fn ollama_appends_v1_and_trims_whitespace_and_slash() {
    assert_eq!(SelfHostedPreset::Ollama.normalize_base_url("  https://o.example.com/ "), "https://o.example.com/v1");
}
#[test]
fn litellm_keeps_existing_v1() {
    assert_eq!(SelfHostedPreset::LiteLlm.normalize_base_url("https://l.example.com/v1"), "https://l.example.com/v1");
}
#[test]
fn preserves_reverse_proxy_prefix() {
    assert_eq!(SelfHostedPreset::Ollama.normalize_base_url("https://example.com/ollama"), "https://example.com/ollama/v1");
}
#[test]
fn custom_only_trims() {
    assert_eq!(SelfHostedPreset::Custom.normalize_base_url(" https://x.io/foo/ "), "https://x.io/foo");
}
#[test]
fn unparseable_input_is_returned_trimmed() {
    assert_eq!(SelfHostedPreset::OpenWebUi.normalize_base_url(" not a url "), "not a url");
}
#[test]
fn only_ollama_skips_api_key() {
    assert!(!SelfHostedPreset::Ollama.requires_api_key());
    assert_eq!(SelfHostedPreset::Ollama.default_api_key(), Some("ollama"));
    assert!(SelfHostedPreset::OpenWebUi.requires_api_key());
    assert!(SelfHostedPreset::LiteLlm.requires_api_key());
}
