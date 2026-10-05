use crate::ai_service::base_connect::{list_model_by_provider, list_providers};
use crate::db_init::initializer_sq::init_sqlite;
use log::{info, LevelFilter};
use longbridge::fundamental::{FinancialReportKind, FinancialReportPeriod, ValuationData};
use longbridge::oauth::{OAuth, OAuthResult};
use longbridge::quote::{OptionQuote, StrikePriceInfo};
use longbridge::{oauth::OAuthBuilder, trade::TradeContext, Config, FundamentalContext};
use longbridge::{quote::QuoteContext, Market};
use serde_json::to_string as to_json;
use std::str::FromStr;
use std::sync::{Arc, LazyLock};
use std::time::{SystemTime, UNIX_EPOCH};
use time::{Date, OffsetDateTime};
use tokio::sync::OnceCell;
use tokio::time::{sleep, Duration};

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
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            greet, market_tem, set_market, lb_auth,list_llm_by_provider,list_ai_providers
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
async fn lb_auth() -> Result<String, String> {
    let _ = init_sqlite().await;
    let _ = env_logger::builder()
        .format_target(false)
        .filter_level(LevelFilter::Debug)
        .try_init();
    let oauth: OAuthResult<OAuth> = OAuthBuilder::new("68cac55f-4bcf-4a00-9726-5bca172b9d6c")
        .build(|url| println!("请访问此 URL 进行授权：{url}"))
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
                Ok(_) => {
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

#[tauri::command]
async fn set_market(market_str: String) -> Result<String, String> {
    let market = Market::from_str(&*market_str);
    match market {
        Ok(m) => {
            MARKET_SAT.get_or_init(|| async { m }).await;
            Ok(format!("success, market set {}", m))
        }
        Err(e) => Err("none supported market".to_string()),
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
async fn list_ai_providers() -> Result<String, String> {
    match list_providers() {
        Ok(arr) => match to_json(&arr) {
            Ok(res) => Ok(res),
            Err(e) => Err(format!("to json failed {}", e)),
        },
        Err(e) => Err(format!("list_providers failed {}", e)),
    }
}

#[tauri::command]
async fn list_llm_by_provider(provider: String) -> Result<String, String> {
    match list_model_by_provider(provider.as_str()).await {
        Ok(arr) => match to_json(&arr) {
            Ok(res) => Ok(res),
            Err(e) => Err(format!("to json failed {}", e)),
        },
        Err(e) => Err(format!("list_model_by_provider failed {}", e)),
    }
}
