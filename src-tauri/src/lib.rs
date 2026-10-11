#![cfg_attr(test, allow(warnings))]
use crate::ai_service::initializer::{
    get_models_or_empty, initialize_llm_cfg, ModelObj, API_KEYS, MODEL_LISTS,
};
use crate::ai_service::with_llm::{list_model_by_provider, list_providers};
use crate::db_init::initializer_sq::init_sqlite;
use crate::db_service::db_service::{
    add_prompt, get_all_prompt_from_db, get_stored_client_id, save_login_client_id,
    save_single_chat_message,
};

use longbridge::fundamental::{FinancialReportKind, FinancialReportPeriod, ValuationData};
use longbridge::oauth::{OAuth, OAuthResult};
use longbridge::quote::{OptionQuote, StrikePriceInfo};
use longbridge::{oauth::OAuthBuilder, trade::TradeContext, Config, FundamentalContext};
use longbridge::{quote::QuoteContext, Market};
use std::collections::HashMap;
use std::error::Error;
use std::str::FromStr;
use std::sync::Mutex;
use std::sync::{Arc, LazyLock};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::bail;
use log::{error, info, LevelFilter};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::{json, to_string as to_json};
use tauri::{Manager, State};
use time::{Date, OffsetDateTime};

use tokio::sync::oneshot;
use tokio::sync::OnceCell;
use tokio::time::{sleep, Duration};

use rig::providers::openai::wire::{Dialect, Quirks};
use rig::providers::openai::OpenAIConfig;
use rig::providers::openai::{self, OpenAI};
use rig::{Agent, AgentBuilder};
use rig_core::client::EnvError;
use rig_core::message::Message;

mod ai_service;
mod db_init;
mod db_service;
mod repo;
mod tool;

pub static LB_CONFIG: LazyLock<OnceCell<Arc<Config>>> = LazyLock::new(|| OnceCell::new());
pub static MARKET_SAT: LazyLock<OnceCell<Market>> = LazyLock::new(|| OnceCell::new());

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            // 👇 在这里初始化并注入你的 ChatState 👇

            // 1. 确定初始值 (可以硬编码，也可以在这里查数据库)
            let initial_id: i64 = 0;
            let result = tauri::async_runtime::block_on(async { init_sqlite().await });
            let _ = env_logger::builder()
                .format_target(false)
                .filter_level(LevelFilter::Debug)
                .try_init();
            // 2. 注入到 Tauri 状态管理器
            app.manage(ChatState {
                history: Mutex::new(HashMap::new()),
            });

            // 如果有其他状态，也在这里一并注入
            // app.manage(OtherState { ... });

            Ok(())
        })
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            greet,
            market_tem,
            set_market,
            lb_auth,
            list_llm_by_provider,
            list_ai_providers,
            chat_with_agent_comp,
            add_or_update_a_prompt,
            get_all_prompts
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[derive(Debug, Deserialize)]
struct RegisterResponse {
    pub client_id: String,
    pub client_id_issued_at: Option<i64>,
    pub client_secret_expires_at: Option<i64>,
    pub client_name: Option<String>,
    pub redirect_uris: Option<Vec<String>>,
    pub grant_types: Option<Vec<String>>,
    pub token_endpoint_auth_method: Option<String>,
    pub response_types: Option<Vec<String>>,
    pub registration_access_token: Option<String>,
    pub registration_client_uri: Option<String>,
}

// todo check
async fn register_client() -> Result<(String, String), String> {
    let client = Client::new();

    let payload = json!({
    "redirect_uris": ["http://localhost:60355/callback"],
    "token_endpoint_auth_method": "none",
    "grant_types": ["authorization_code", "refresh_token"],
    "response_types": ["code"],
    "client_name": "My Longbridge OpenAPI"
    });

    let res = client
        .post("https://openapi.longbridge.com/oauth2/register")
        .header("Content-Type", "application/json")
        .json(&payload)
        .send()
        .await;

    match res {
        Ok(r) => {
            let payload = r.json::<RegisterResponse>().await;

            match payload {
                Ok(load) => Ok((
                    load.client_id,
                    load.registration_client_uri.unwrap_or("".to_string()),
                )),
                Err(e) => Err(format!(
                    "Error while processing registration response: {}",
                    e
                )),
            }
        }
        Err(e) => Err(format!("Error register client id: {}", e)),
    }
}

async fn get_client_id() -> Option<String> {
    let db_client_id = get_stored_client_id().await;
    if db_client_id.is_some() {
        info!("Using stored client id: {}", db_client_id.clone().unwrap());
        db_client_id
    } else {
        match register_client().await {
            Ok(res) => {
                let _ = save_login_client_id(&res.0).await;
                info!("Using register_client: {}", res.1);
                Some(res.0)
            }
            Err(e) => {
                error!("get client id from longbrige failed {}", e);
                None
            }
        }
    }
}

#[tauri::command]
async fn lb_auth() -> Result<String, String> {
    let _ = init_sqlite().await;
    let client_id = get_client_id().await;
    if client_id.is_none() {
        return Err("get client id failed".to_string());
    }

    let empty_auth_file = check_authed();
    info!("auth before: {}", empty_auth_file);

    info!("OAuthBuilder::new(client_id.unwrap())");
    let oauth: OAuthResult<OAuth> = OAuthBuilder::new(client_id.unwrap())
        .build(|url| {
            info!("请访问此 URL 进行授权：{url}");
            if empty_auth_file {
                let _ = open::that_detached(&url);
            }
        })
        .await;

    match oauth {
        Ok(res) => {
            info!("oauth {:?}", res);
            LB_CONFIG
                .get_or_init(|| async { Arc::new(Config::from_oauth(res)) })
                .await;
            let cfg = (*LB_CONFIG.get().unwrap()).clone();
            info!("{:?}", &cfg);

            let (t_ctx, _) = TradeContext::new(cfg);
            let resp = t_ctx.account_balance(None).await;
            match resp {
                Ok(account_balance) => {
                    info!("account balance {:?} ", account_balance);
                    // panic!("trading enabled account not support!!!!!")
                }
                Err(e) => {
                    info!(" get trade accounts failed err : {} ", e)
                }
            }

            Ok(String::from("auth success"))
        }
        Err(err) => Err(format!("auth failed {}", err)),
    }
}

fn check_authed() -> bool {
    let lb_token = dirs_next::home_dir()
        .unwrap()
        .join(".longbridge")
        .join("openapi")
        .join("tokens");
    lb_token.exists() && lb_token.is_dir() && !lb_token.is_empty()
}

#[tauri::command]
async fn set_market(market_str: String) -> Result<String, String> {
    let market = Market::from_str(&*market_str);
    match market {
        Ok(m) => {
            MARKET_SAT.get_or_init(|| async { m }).await;
            Ok(format!("success, market set {}", m))
        }
        Err(_) => Err("none supported market".to_string()),
    }
}

#[tauri::command]
async fn market_tem(market: String) -> Result<String, String> {
    let config = LB_CONFIG.get();
    match config {
        None => Err("not login".to_string()),
        Some(cfg) => {
            let (ctx, _) = QuoteContext::new((*cfg).clone());
            match Market::from_str(&*market) {
                Ok(m) => {
                    let resp = ctx.market_temperature(m).await;
                    Ok(format!("tem {:?}", resp))
                }
                Err(_) => Err("none supported market".to_string()),
            }
        }
    }
}

#[tauri::command]
async fn list_ai_providers() -> Result<Vec<String>, String> {
    match list_providers() {
        Ok(res) => Ok(res),
        Err(e) => Err(format!("get providers failed {}", e)),
    }
}

#[tauri::command]
async fn list_llm_by_provider(provider: String) -> Result<Vec<String>, String> {
    match list_model_by_provider(provider.as_str()).await {
        Ok(res) => Ok(res),
        Err(e) => Err(format!("get models failed {}", e)),
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
struct SimpleMessage {
    role: String,
    content: String,
}

pub struct ChatState {
    pub history: Mutex<HashMap<String, SimpleMessage>>,
}

// 每轮新对话都生成一个 conversion_id, 每次都携带. 前端每次只传最新的一条对话
// TODO 根据剩余最大上下文窗口近似压缩上下文

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
struct BackMessage {
    msg: String,
    id: i64,
    role: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ChatRequestDto {
    conversion_id: String,
    user_message: String,
    provider: String,
    model_name: String,
    sys_prompt: String,
    sys_prompt_id: i64,
}

#[tauri::command]
async fn chat_with_agent_comp(
    all_message: State<'_, ChatState>,
    chat_payload: ChatRequestDto,
) -> Result<BackMessage, String> {
    let tmp = chat_payload.clone();
    info!("chat_with_agent_comp, arg {:?} ", tmp);

    let former_msg_id = save_single_chat_message(
        &*chat_payload.user_message,
        &*chat_payload.conversion_id,
        "user",
        chat_payload.sys_prompt_id,
    )
    .await
    .unwrap();
    let provider = chat_payload.provider.clone();
    let cfg = API_KEYS.get(&provider);
    if cfg.is_none() {
        return Err(format!("not configured provider {}", provider));
    }
    info!("chat_with_agent_comp arg {:?}", tmp);
    let config = cfg.clone().unwrap();
    let key = config.api_key.clone();
    let base = config.base_url.clone();
    let config = OpenAIConfig::new(key).with_base_url(base).client();
    let model = config.completion(chat_payload.model_name);

    let prompt = chat_payload.sys_prompt.clone();

    let agent = AgentBuilder::new(model).preamble(&*prompt).build();

    match agent.prompt(&chat_payload.user_message).await {
        Ok(answer) => {
            let former_msg_id = save_single_chat_message(
                &*answer.output(),
                &*chat_payload.conversion_id,
                "user",
                chat_payload.sys_prompt_id,
            )
            .await
            .unwrap();
            Ok(BackMessage {
                msg: answer.output(),
                id: former_msg_id,
                role: "assistant".to_string(),
            })
        }
        Err(e) => Err(format!("prompt failed {}", e)),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Prompt {
    pub id: Option<i64>,
    pub name: String,
    pub summary: String,
    pub content: String,
}

#[tauri::command]
async fn add_or_update_a_prompt(prompt_payload: Prompt) -> Result<i64, String> {
    match add_prompt(&prompt_payload).await {
        Ok(id) => Ok(id),
        Err(err) => Err(format!("add_prompt failed: {}", err)),
    }
}

#[tauri::command]
async fn get_all_prompts() -> Result<Vec<Prompt>, String> {
    match get_all_prompt_from_db().await {
        Ok(res) => Ok(res),
        Err(err) => Err(format!("get all prompt id names failed: {}", err)),
    }
}

#[cfg(test)]
mod tests {
    use super::*; // 引用当前文件的代码
    #[tokio::test]
    async fn test_auth() {
        let _ = lb_auth().await;
    }

    #[tokio::test]
    async fn test_check_auth() {
        let _ = init_sqlite().await;
        let _ = env_logger::builder()
            .format_target(false)
            .filter_level(LevelFilter::Info)
            .try_init();
        info!("res+++++++++++++++++++++++++ {}", check_authed())
    }
}
