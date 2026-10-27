#![cfg_attr(test, allow(warnings))]

use crate::db_init::initializer_sq::init_sqlite;

use std::collections::HashMap;
use std::error::Error;
use std::fs;
use std::str::FromStr;

use crate::ai_service::structs::ChatState;
use crate::api::ai_api::{
    add_or_update_a_prompt, add_update_llm_provider, cancel_current_chat, chat_with_agent_comp,
    delete_a_prompt, delete_conversions, get_all_conversions, get_all_msg_same_con,
    get_all_prompts, list_ai_providers, list_llm_by_provider,
};
use api::lb_api::{lb_auth, market_tem, set_market};
use log::{error, info, LevelFilter};
use parking_lot::Mutex as ParkingLock;
use serde::{Deserialize, Serialize};
use tauri::Manager;
use time::macros::format_description;
use time::OffsetDateTime;

mod ai_service;
mod api;
mod custom_err;
mod db_init;
mod from_lb;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let result = tauri::async_runtime::block_on(async { init_sqlite().await });

            // 注入到 Tauri 状态管理器
            app.manage(ChatState {
                cancel_token: ParkingLock::new(HashMap::new()),
                history: ParkingLock::new(HashMap::new()),
            });

            // 如果有其他状态，也在这里一并注入
            // app.manage(OtherState { ... });
            match setup_logger() {
                Ok(_) => {}
                Err(e) => {
                    error!("set log failed{}", e);
                }
            };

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
            get_all_prompts,
            delete_a_prompt,
            get_all_conversions,
            delete_conversions,
            get_all_msg_same_con,
            cancel_current_chat,
            add_update_llm_provider
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

const LOG_TIME_FORMAT: &[time::format_description::FormatItem<'_>] =
    format_description!("[year]-[month]-[day] [hour]:[minute]:[second].[subsecond digits:3]");

fn setup_logger() -> Result<(), Box<dyn Error>> {
    let home = dirs_next::home_dir()
        .unwrap()
        .join(".lb_agent")
        .join("logs");
    fs::create_dir_all(&home)?;
    let log_file = home.join("app.log");
    fern::Dispatch::new()
        .format(|out, message, record| {
            let now = OffsetDateTime::now_local().unwrap_or_else(|_| OffsetDateTime::now_utc());
            out.finish(format_args!(
                "[{}][{}][{}] {}",
                now.format(LOG_TIME_FORMAT).unwrap(),
                record.level(),
                record.target(),
                message
            ))
        })
        .level(LevelFilter::Debug)
        .chain(std::io::stdout())
        .chain(fern::log_file(log_file)?) // 输出到指定文件
        .apply()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*; // 引用当前文件的代码
    #[tokio::test]
    async fn test_auth() {
        let _ = lb_auth().await;
    }

    #[tokio::test]
    async fn test_log() {
        setup_logger().expect("Failed to setup logger");
        info!("logging setup");
        info!("logging dddddd");
    }
}
