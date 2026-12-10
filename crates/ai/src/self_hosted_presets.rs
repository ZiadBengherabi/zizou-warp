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

    pub fn schema(self) -> CustomEndpointSchema {
        match self {
            Self::OpenWebUi | Self::Ollama | Self::LiteLlm | Self::Custom => {
                CustomEndpointSchema::OpenaiChatCompletions
            }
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

#[cfg(test)]
#[path = "self_hosted_presets_tests.rs"]
mod tests;
