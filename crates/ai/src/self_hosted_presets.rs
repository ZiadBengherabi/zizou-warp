use std::time::Duration;

use serde::Deserialize;
use url::Url;

use crate::api_keys::CustomEndpointSchema;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SelfHostedPreset {
    OpenWebUi,
    Ollama,
    LiteLlm,
    #[default]
    Custom,
}

impl SelfHostedPreset {
    pub const ALL: [SelfHostedPreset; 4] = [
        SelfHostedPreset::OpenWebUi,
        SelfHostedPreset::Ollama,
        SelfHostedPreset::LiteLlm,
        SelfHostedPreset::Custom,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            Self::OpenWebUi => "Open WebUI",
            Self::Ollama => "Ollama",
            Self::LiteLlm => "LiteLLM",
            Self::Custom => "Custom",
        }
    }

    /// `None` means the preset leaves the user's schema choice untouched.
    pub fn schema(self) -> Option<CustomEndpointSchema> {
        match self {
            Self::OpenWebUi | Self::Ollama | Self::LiteLlm => {
                Some(CustomEndpointSchema::OpenaiChatCompletions)
            }
            Self::Custom => None,
        }
    }

    pub fn api_path(self) -> Option<&'static str> {
        match self {
            Self::OpenWebUi => Some("/api/v1"),
            Self::Ollama | Self::LiteLlm => Some("/v1"),
            Self::Custom => None,
        }
    }

    pub fn requires_api_key(self) -> bool {
        match self {
            Self::Ollama => false,
            Self::OpenWebUi | Self::LiteLlm | Self::Custom => true,
        }
    }

    pub fn default_api_key(self) -> Option<&'static str> {
        match self {
            Self::Ollama => Some("ollama"),
            Self::OpenWebUi | Self::LiteLlm | Self::Custom => None,
        }
    }

    pub fn url_placeholder(self) -> &'static str {
        match self {
            Self::OpenWebUi => "https://openwebui.example.com",
            Self::Ollama => "https://ollama.example.com",
            Self::LiteLlm => "https://litellm.example.com",
            Self::Custom => "Please include 'https://'",
        }
    }

    pub fn normalize_base_url(self, input: &str) -> String {
        let trimmed = input.trim();
        let Ok(mut url) = Url::parse(trimmed) else {
            return trimmed.to_string();
        };
        let path = url.path().trim_end_matches('/').to_string();
        let new_path = match self.api_path() {
            None => path,
            Some(api_path) if path.ends_with(api_path) => path,
            Some(api_path) => {
                let rewritten = (self == Self::OpenWebUi)
                    .then(|| {
                        path.strip_suffix("/v1")
                            .or_else(|| path.strip_suffix("/api"))
                            .map(|prefix| format!("{prefix}{api_path}"))
                    })
                    .flatten();
                rewritten.unwrap_or_else(|| format!("{path}{api_path}"))
            }
        };
        url.set_path(&new_path);
        url.as_str().trim_end_matches('/').to_string()
    }
}

const MODEL_DISCOVERY_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelDiscoveryError {
    Unauthorized,
    WrongApiPath,
    Http(u16),
    Unreachable(String),
    InvalidResponse,
}

impl ModelDiscoveryError {
    pub fn user_message(&self) -> String {
        match self {
            Self::Unauthorized => "The endpoint rejected the API key.".to_string(),
            Self::WrongApiPath => {
                "No models API at this base URL. Check the provider and the base URL.".to_string()
            }
            Self::Http(code) => format!("The endpoint returned HTTP {code}."),
            Self::Unreachable(err) => format!("Could not reach the endpoint: {err}"),
            Self::InvalidResponse => {
                "The endpoint did not return an OpenAI-style model list.".to_string()
            }
        }
    }
}

#[derive(Deserialize)]
struct ModelsResponse {
    data: Vec<ModelEntry>,
}

#[derive(Deserialize)]
struct ModelEntry {
    id: String,
}

pub fn parse_models_response(body: &str) -> Result<Vec<String>, ModelDiscoveryError> {
    let response: ModelsResponse =
        serde_json::from_str(body).map_err(|_| ModelDiscoveryError::InvalidResponse)?;
    let mut ids: Vec<String> = response.data.into_iter().map(|entry| entry.id).collect();
    ids.sort();
    ids.dedup();
    Ok(ids)
}

pub fn classify_status(status: u16) -> Option<ModelDiscoveryError> {
    match status {
        200..=299 => None,
        401 | 403 => Some(ModelDiscoveryError::Unauthorized),
        404 | 405 => Some(ModelDiscoveryError::WrongApiPath),
        other => Some(ModelDiscoveryError::Http(other)),
    }
}

pub async fn fetch_models(
    base_url: &str,
    api_key: &str,
) -> Result<Vec<String>, ModelDiscoveryError> {
    let response = http_client::Client::new_external()
        .get(format!("{base_url}/models"))
        .bearer_auth(api_key)
        .timeout(MODEL_DISCOVERY_TIMEOUT)
        .send()
        .await
        .map_err(|err| ModelDiscoveryError::Unreachable(err.to_string()))?;

    if let Some(err) = classify_status(response.status().as_u16()) {
        return Err(err);
    }
    let body = response
        .text()
        .await
        .map_err(|err| ModelDiscoveryError::Unreachable(err.to_string()))?;
    parse_models_response(&body)
}

#[cfg(test)]
#[path = "self_hosted_presets_tests.rs"]
mod tests;
