use crate::custom_err::apperror::{AppError, ErrorResponse};
use crate::from_lb::lb_data_tools::{get_config, LB_CONFIG, MARKET_SAT};
use crate::from_lb::lb_db_service::{get_stored_client_id, save_login_client_id};
use crate::from_lb::lb_structs::RegisterResponse;
use log::{error, info};
use longbridge::oauth::{OAuth, OAuthBuilder, OAuthResult};
use longbridge::{Config, Market, QuoteContext, TradeContext};
use reqwest::Client;
use serde_json::json;
use std::str::FromStr;
use std::sync::{Arc, LazyLock};
use tokio::sync::OnceCell;

async fn get_client_id() -> Result<Option<String>, AppError> {
    let db_client_id = get_stored_client_id().await?;
    if db_client_id.is_some() {
        info!("Using stored client id: {}", db_client_id.clone().unwrap());
        Ok(db_client_id)
    } else {
        let res = register_client().await?;
        Ok(Some(res.0))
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

// todo check
async fn register_client() -> Result<(String, String), AppError> {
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
        .await?;
    let payload = res.json::<RegisterResponse>().await?;
    Ok((
        payload.client_id,
        payload.registration_client_uri.unwrap_or("".to_string()),
    ))
}

pub async fn auth_to_lb() -> Result<String, AppError> {
    let client_id = get_client_id().await?;
    if client_id.is_none() {
        return Err(AppError::Unknown("授权失败 获得 client 失败".to_string()));
    }

    let empty_auth_file = check_authed();
    info!("auth before: {}", empty_auth_file);

    info!("OAuthBuilder::new(client_id.unwrap())");
    let oauth: OAuth = OAuthBuilder::new(client_id.unwrap())
        .build(|url| {
            info!("请访问此 URL 进行授权：{url}");
            if empty_auth_file {
                let _ = open::that_detached(&url);
            }
        })
        .await
        .map_err(|e| AppError::BrokerAuthError(format!("长桥 OAuth 授权流程失败: {}", e)))?;
    info!("oauth {:?}", oauth);
    LB_CONFIG.get_or_init(|| Arc::new(Config::from_oauth(oauth)));
    let cfg = LB_CONFIG.get().unwrap().clone();
    info!("{:?}", &cfg);

    let (t_ctx, _) = TradeContext::new(cfg);
    let resp = t_ctx.account_balance(None).await;
    match resp {
        Ok(account_balance) => {
            info!("account balance {:?} ", account_balance);
            // panic!("trading enabled account not support!!!!!")
            Ok("授权成功 获得account balance 成功".to_string())
        }
        Err(e) => Err(AppError::Unknown(format!(
            "授权成功 获得account balance 失败 {}",
            e
        ))),
    }
}

pub async fn set_current_market(market_str: String) -> Result<Market, AppError> {
    let m = Market::from_str(&*market_str)
        .map_err(|e| AppError::ParseError("market 枚举转化失败".to_string()))?;
    let _ = MARKET_SAT.get_or_init(|| m);
    Ok(m)
}

pub async fn get_current_market_temp(market: String) -> Result<String, AppError> {
    let config = get_config()?;

    let (ctx, _) = QuoteContext::new(config);
    match Market::from_str(&*market) {
        Ok(m) => {
            let resp = ctx.market_temperature(m).await;
            Ok(format!("tem {:?}", resp))
        }
        Err(_) => Err(AppError::ValidationError("不支持的市场 ".to_string())),
    }
}
