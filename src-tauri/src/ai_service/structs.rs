use parking_lot::Mutex as ParkingLock;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use std::collections::HashMap;
use tokio_util::sync::CancellationToken;
use time::OffsetDateTime;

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



#[derive(Debug, Clone, Serialize, Deserialize, Hash, PartialEq, Eq)]
pub struct LLMConfigIn {
    pub api_key: String,
    pub base_url: String,
    pub provider_name: String,

    pub openai_like: Option<bool>,

    pub models_list_fetch_url: Option<String>,

    pub completions_url: Option<String>,

    pub responses_url: Option<String>,

    pub default_thinkable: Option<bool>,

    pub use_as_default: Option<bool>,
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

fn openai_like_default_set() -> bool {
    true
}

fn completions_url_default_set() -> String {
    "/chat/completions".to_string()
}

fn responses_url_default_set() -> String {
    "/responses".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]

pub struct ChatMessageDbOut {
    pub id: i64,
    pub conversation_id: String,
    pub message_id: i64,
    pub message: String,
    pub role: String,
}
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ChatMessageDbIn {
    pub conversation_id: String,
    pub message_id: i64,
    pub message: String,
    pub role: String,
    pub isolated: bool,
    pub prompt_id: i64,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct PromptDBIn {
    pub name: String,
    pub summary: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct PromptDBOut {
    pub id: i64,
    pub name: String,
    pub summary: String,
    pub content: String,
}

/// 数据库查询返回的完整消息结构
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ChatMessageDBFull {
    pub id: i64,
    pub conversation_id: String,
    pub message_id: i64,
    pub message: String,
    pub role: String,
    pub isolated: bool,
    pub system_prompt_id: Option<i32>,

    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,

    #[serde(with = "time::serde::rfc3339::option")]
    pub deleted_at: Option<OffsetDateTime>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct BackMessage {
    pub msg: String,
    pub id: i64,
    pub role: String,
    pub conversation: Option<ConversationResp>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatRequestDto {
    pub conversion_id: String,
    pub user_message: String,
    pub provider: String,
    pub model_name: String,
    pub sys_prompt: String,
    pub sys_prompt_id: i64,
    pub id: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Prompt {
    pub id: Option<i64>,
    pub name: String,
    pub summary: String,
    pub content: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct SimpleMessage {
    pub(crate) role: String,
    pub(crate) content: String,
}

pub struct ChatState {
    pub cancel_token: ParkingLock<HashMap<String, CancellationToken>>,
    pub history: ParkingLock<HashMap<String, Vec<SimpleMessage>>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")] // 💡 Tauri 最佳实践：自动将 snake_case 转为前端的 camelCase
pub struct ConversationDBFull {
    pub id: i64,
    pub conversation_id: String,
    pub name: String,
    pub isolated: bool,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339::option")]
    pub deleted_at: Option<OffsetDateTime>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ConversationStateDBIn {
    pub name: String,
    pub conversation_id: String,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ConversationResp {
    pub id: i64,
    pub conversation_id: String,
    pub name: String,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}
