#![cfg_attr(test, allow(warnings))]

use crate::custom_err::apperror::ErrorResponse;
use crate::from_lb::methods::{auth_to_lb, get_current_market_temp, set_current_market};

#[tauri::command]
pub async fn lb_auth() -> Result<String, ErrorResponse> {
    auth_to_lb()
        .await
        .map(|_| "长桥授权成功".to_string())
        .map_err(ErrorResponse::from)
}

#[tauri::command]
pub async fn set_market(market_str: String) -> Result<String, ErrorResponse> {
    set_current_market(market_str)
        .await
        .map(|_| "设置成功".to_string())
        .map_err(ErrorResponse::from)
}

#[tauri::command]
pub async fn market_tem(market: String) -> Result<String, ErrorResponse> {
    get_current_market_temp(market)
        .await
        .map(|res| res)
        .map_err(ErrorResponse::from)
}
