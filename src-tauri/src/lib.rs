#![cfg_attr(test, allow(warnings))]

use crate::db_init::initializer_sq::init_sqlite;

use std::collections::HashMap;
use std::error::Error;
use std::str::FromStr;
use std::sync::Mutex;

use log::{error, info, LevelFilter};
use parking_lot::Mutex as ParkingLock;
use serde::{Deserialize, Serialize};
use tauri::Manager;

use crate::ai_service::structs::ChatState;
use crate::api::ai_api::{
    add_or_update_a_prompt, cancel_current_chat, chat_with_agent_comp, delete_conversions,
    get_all_conversions, get_all_msg_same_con, get_all_prompts, list_ai_providers,
    list_llm_by_provider,delete_a_prompt
};
use api::lb_api::{lb_auth, market_tem, set_market};

mod ai_service;
mod api;
mod custom_err;
mod db_init;
mod from_lb;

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
                cancel_token: ParkingLock::new(HashMap::new()),
                history: ParkingLock::new(HashMap::new()),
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
            get_all_prompts,
            delete_a_prompt,
            get_all_conversions,
            delete_conversions,
            get_all_msg_same_con,
            cancel_current_chat
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg(test)]
mod tests {
    use super::*; // 引用当前文件的代码
    #[tokio::test]
    async fn test_auth() {
        let _ = lb_auth().await;
    }
}
