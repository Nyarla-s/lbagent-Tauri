use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct BuiltInApiInfo {
    api_name: String,
    api_description: String,
    api_load: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct JsonSystemTemplate {
    description: String,
    example_str_input: String,
    json_out_put_example: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Hash, PartialEq, Eq)]
pub struct LLMConfig {
    pub api_key: String,
    pub base_url: String,
    pub provider_name: String,
    #[serde(default = "openai_like_default_set")]
    pub openai_like: bool,
    #[serde(default = "models_list_url_default_set")]
    pub models_list_fetch_url: String,

    #[serde(default = "completions_url_default_set")]
    pub completions_url: String,

    #[serde(default = "responses_url_default_set")]
    pub responses_url: String,

    #[serde(default = "default_thinkable_set")]
    pub default_thinkable: bool,
    #[serde(default = "use_as_default_set")]
    pub use_as_default: bool,
}

fn default_thinkable_set() -> bool {
    false
}

fn use_as_default_set() -> bool {
    true
}

fn models_list_url_default_set() -> String {
    "/models".to_string()
}

fn model_list_set() -> Vec<String> {
    Vec::new()
}

fn openai_like_default_set() -> bool {
    true
}

fn completions_url_default_set() -> String {
    "/chat/completions".to_string()
}

fn responses_url_default_set() -> String {
    "/responses".to_string()
}
