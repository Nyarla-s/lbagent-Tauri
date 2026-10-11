use crate::db_init::initializer_sq::{create_all_tables, create_db, SQLITE_POOL};
use crate::repo::sqlite_repo::{
    add_base_financial_data_batch, add_option_quote_batch, batch_insert_stock_ratings,
    batch_insert_stock_sub_valuations, batch_insert_stock_sum_valuations,
    batch_insert_sub_stock_ratings, get_all_prompts, get_cfg_by_attribute, get_prompt_by_id,
    insert_cfg, insert_chat_message, insert_prompt, update_prompt_by_id, upsert_by_attribute,
    BaseFinancialDataRow, ChatMessageDbOut, PromptDBOut,
};
use crate::tool::common_tool::{
    option_quote2option_quote_row, stock_rating2sub_stock_ratings_row,
    valuation_data2valuation_sum_row, valuation_metric_data2sub_valuation_row,
};
use log::{error, info};
use longbridge::fundamental::StockRatings;

use crate::ai_service::with_llm::{list_model_by_provider, list_providers};
use crate::db_init::initializer_sq::init_sqlite;

use crate::tool::common_tool::parse_financial_json;
use crate::PromptPayLoad;
use anyhow::{anyhow, bail, Context, Result};
use log::LevelFilter;
use longbridge::fundamental::{FinancialReportKind, FinancialReportPeriod, ValuationData};
use longbridge::oauth::{OAuth, OAuthResult};
use longbridge::quote::{OptionQuote, StrikePriceInfo};
use longbridge::{oauth::OAuthBuilder, trade::TradeContext, Config, FundamentalContext};
use longbridge::{quote::QuoteContext, Market};
use serde::{Deserialize, Serialize};
use serde_json::to_string as to_json;
use sqlx::{Error, SqlitePool};
use std::str::FromStr;
use std::sync::{Arc, LazyLock};
use std::time::{SystemTime, UNIX_EPOCH};
use time::{Date, OffsetDateTime};
use tokio::sync::OnceCell;
use tokio::time::{sleep, Duration};

pub static LB_CONFIG: LazyLock<OnceCell<Arc<Config>>> = LazyLock::new(|| OnceCell::new());
pub static MARKET_SAT: LazyLock<OnceCell<Market>> = LazyLock::new(|| OnceCell::new());

pub async fn start_db() -> Result<String> {
    info!("Starting DB ...");
    let _ = create_db().await;
    create_all_tables().await
}

pub async fn save_option_details(details: &Vec<OptionQuote>) -> Result<u64> {
    info!("Saving option details");
    let pool_get = SQLITE_POOL.get();
    match pool_get {
        None => {
            bail!("db not initialized");
        }
        Some(pool) => {
            let res = add_option_quote_batch(&option_quote2option_quote_row(details), pool).await;
            match res {
                Ok(re) => {
                    info!("Successfully added option quote , len {} ", re);
                    Ok(re)
                }
                Err(e) => {
                    bail!("add option quote failed, error: {}", e);
                }
            }
        }
    }
}

pub async fn save_base_financial_data(data: &Vec<BaseFinancialDataRow>) -> Result<u64, String> {
    info!("Saving BaseFinancialData");
    let pool_get = SQLITE_POOL.get();
    match pool_get {
        None => Err("db not initialized".to_string()),
        Some(pool) => {
            let res = add_base_financial_data_batch(data, pool).await;
            match res {
                Ok(re) => {
                    info!("Successfully base financial data , len {} ", re);
                    Ok(re)
                }
                Err(e) => Err(format!("save base financial data, error: {}", e)),
            }
        }
    }
}

pub async fn save_ratings_data(data: StockRatings, symbol: &str) -> Result<u64> {
    info!("Saving StockRatings");
    let pool_get = SQLITE_POOL.get();
    match pool_get {
        None => {
            bail!("db not initialized");
        }
        Some(pool) => {
            let sub_ratings = stock_rating2sub_stock_ratings_row(data, symbol);

            let res = batch_insert_sub_stock_ratings(pool, sub_ratings).await;
            match res {
                Ok(re) => {
                    info!("Successfully sub_stock_ratings , len {} ", re);
                    Ok(re)
                }
                Err(e) => {
                    bail!("save sub_stock_ratings, error: {}", e);
                }
            }
        }
    }
}

pub async fn save_valuations_data(data: &ValuationData, symbol: &str) -> Result<(u64, u64)> {
    let pool_get = SQLITE_POOL.get();
    match pool_get {
        None => {
            bail!("db not initialized");
        }
        Some(pool) => {
            let sum_valuation = valuation_data2valuation_sum_row(data, symbol);
            let sub_valuation = valuation_metric_data2sub_valuation_row(data, symbol);

            let sum_res = batch_insert_stock_sum_valuations(pool, &sum_valuation).await;
            let sub_res = batch_insert_stock_sub_valuations(pool, &sub_valuation).await;

            let mut sum_res_num: u64 = 0;
            match sum_res {
                Ok(re) => {
                    info!("Successfully sum_valuation {}, len {} ", symbol, re);
                    sum_res_num = re;
                }
                Err(e) => {
                    bail!("save valuation {}, error: {}", symbol, e);
                }
            }
            let mut sub_res_num: u64 = 0;

            match sub_res {
                Ok(re) => {
                    info!("Successfully sub_valuation saved {}, len {} ", symbol, re);
                    sub_res_num = re;
                }
                Err(e) => {
                    bail!("save sub_valuation stock {}, error: {}", symbol, e);
                }
            }

            Ok((sum_res_num, sub_res_num))
        }
    }
}

// #[napi(js_name = "get_single_stock_option_details")]
pub async fn get_single_stock_option_details(stock_symbol: String) -> Result<String> {
    let config = LB_CONFIG.get();
    match config {
        None => bail!("not login"),
        Some(cfg) => match MARKET_SAT.get() {
            None => bail!("market not set"),
            Some(market) => {
                let (ctx, _) = QuoteContext::new((*cfg).clone());
                let sb = format!("{}.{}", stock_symbol, market);
                let date_list = get_option_expiry_date_list(&*sb, ctx.clone()).await;
                let mut strike_info_list: Vec<StrikePriceInfo> = Vec::new();

                for date_item in date_list {
                    let tmp = get_option_link(&*sb, date_item, ctx.clone()).await;
                    strike_info_list.extend(tmp)
                }

                info!("total strike_info_list  {}", strike_info_list.len());

                let mut strike_symbol_list: Vec<String> = Vec::new();
                for strike_info in strike_info_list {
                    strike_symbol_list.push(strike_info.call_symbol);
                    strike_symbol_list.push(strike_info.put_symbol);
                }

                info!("total strike_symbol_list  {}", strike_symbol_list.len());

                let mut i = 0;

                let chunks = strike_symbol_list.chunks(500);
                info!("total chunks {}", chunks.len());
                let mut options_detail_list: Vec<OptionQuote> = Vec::new();
                for strike_symbol_chunk in chunks {
                    let timetmp = SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap()
                        .as_millis();
                    let tmp = get_options_details(&strike_symbol_chunk.to_vec(), ctx.clone()).await;

                    info!(
                        "chunk size {} , tmp options size {} , time stamp {}",
                        strike_symbol_chunk.len(),
                        tmp.len(),
                        timetmp
                    );

                    options_detail_list.extend(tmp);
                    info!(
                        "di {} ci,options_detail_list len {}",
                        i,
                        options_detail_list.len()
                    );
                    i = i + 1;

                    sleep(Duration::from_secs(20)).await;
                }

                // Serialize to JSON first, then move data into the spawned task to avoid cloning
                let json_result = to_json(&options_detail_list);
                tokio::spawn(async move {
                    if let Err(e) = save_option_details(&options_detail_list).await {
                        log::error!("Failed to save option details: {:?}", e);
                    }
                });

                match json_result {
                    Ok(json) => Ok(json),
                    Err(e) => bail!("parse json failed: {}", e),
                }
            }
        },
    }
}

// #[napi(js_name = "get_single_stock_financial_report")]
pub async fn get_single_stock_financial_report(
    stock_symbol: String,
    kind_str: String,
    period_str: String,
) -> Result<String> {
    let config = LB_CONFIG.get();
    match config {
        None => bail!("not login"),
        Some(cfg) => match MARKET_SAT.get() {
            None => bail!("market not set"),
            Some(market) => {
                let ctx = FundamentalContext::new((*cfg).clone());

                let sb = format!("{}.{}", stock_symbol, market);
                let kind = match kind_str.as_str() {
                    "IS" => FinancialReportKind::IncomeStatement,
                    "BS" => FinancialReportKind::BalanceSheet,
                    "CF" => FinancialReportKind::CashFlow,
                    _ => FinancialReportKind::All,
                };

                let period = match period_str.as_str() {
                    "af" => Option::from(FinancialReportPeriod::Annual),
                    "saf" => Option::from(FinancialReportPeriod::SemiAnnual),
                    "q1" => Option::from(FinancialReportPeriod::Q1),
                    "q2" => Option::from(FinancialReportPeriod::Q2),
                    "q3" => Option::from(FinancialReportPeriod::Q3),
                    "qf" => Option::from(FinancialReportPeriod::QuarterlyFull),
                    "3q" => Option::from(FinancialReportPeriod::ThreeQ),
                    _ => None,
                };

                match ctx.financial_report(sb.clone(), kind, period).await {
                    Ok(res) => {
                        match parse_financial_json(
                            &*res.list.to_string(),
                            &*sb,
                            OffsetDateTime::now_utc().unix_timestamp(),
                        ) {
                            Ok(reports) => match save_base_financial_data(&reports).await {
                                Ok(saved_rows) => {
                                    Ok(format!("financial data saved {} rows ", saved_rows))
                                }
                                Err(e) => {
                                    bail!("save financial report data to db failed: {}", e)
                                }
                            },
                            Err(e) => bail!("parse financial json failed: {}", e),
                        }
                    }
                    Err(e) => bail!("get data from lb failed: {}", e),
                }
            }
        },
    }
}

// #[napi(js_name = "get_single_stock_ratings")]
pub async fn get_single_stock_ratings(stock_symbol: String) -> Result<String> {
    let config = LB_CONFIG.get();
    match config {
        None => bail!(("not login")),
        Some(cfg) => match MARKET_SAT.get() {
            None => bail!("market not set"),
            Some(market) => {
                let ctx = FundamentalContext::new((*cfg).clone());
                let sb = format!("{}.{}", stock_symbol, market);
                let resp = ctx.ratings(&sb).await;
                match resp {
                    Ok(res) => {
                        info!("{}", to_json(&res).unwrap());
                        match save_ratings_data(res, &*stock_symbol).await {
                            Ok(res) => Ok(format!(
                                "get single {} ratings success total {}",
                                stock_symbol, res
                            )),
                            Err(e) => bail!("save  ratings data from lb failed: {}", e),
                        }
                    }
                    Err(e) => bail!("get_single_stock_ratings get data from lb failed: {}", e),
                }
            }
        },
    }
}

// #[napi(js_name = "get_single_stock_valuation")]
pub async fn get_single_stock_valuation(stock_symbol: String) -> Result<String> {
    let config = LB_CONFIG.get();
    match config {
        None => bail!("not login"),
        Some(cfg) => match MARKET_SAT.get() {
            None => bail!("market not set"),
            Some(market) => {
                let ctx = FundamentalContext::new((*cfg).clone());
                let sb = format!("{}.{}", stock_symbol, market);
                let resp = ctx.valuation(&sb).await;
                match resp {
                    Ok(res) => {
                        // info!("{}", to_json(&res).unwrap());
                        // 卧槽开眼了为什么这也能报错
                        // let res: ValuationData = serde_json::from_str(&*serde_json::to_string(&res).unwrap()).unwrap();
                        let res = save_valuations_data(&res, &*stock_symbol).await;
                        match res {
                            Ok(save_res) => Ok(format!(
                                "valuation saved {} , sub valuation saved {}",
                                save_res.0, save_res.1
                            )),
                            Err(e) => bail!("save get_single_stock_valuation failed: {}", e),
                        }
                    }
                    Err(e) => bail!("get_single_stock_valuation get data from lb failed: {}", e),
                }
            }
        },
    }
}

pub async fn save_login_client_id(id: &str) -> Result<String> {
    let pool_get = SQLITE_POOL.get();
    match pool_get {
        None => {
            bail!("db not initialized");
        }
        Some(pool) => {
            let res = insert_cfg(pool, "client_id", id).await;
            match res {
                Ok(re) => {
                    info!("Successfully save client_id , len {} ", re);
                    Ok(id.to_string())
                }
                Err(e) => {
                    bail!("save client_id failed, error: {}", e);
                }
            }
        }
    }
}

pub async fn get_stored_client_id() -> Option<String> {
    let pool_get = SQLITE_POOL.get();
    match pool_get {
        None => None,
        Some(pool) => {
            let res = get_cfg_by_attribute(pool, "client_id").await;
            match res {
                Ok(re) => {
                    info!("Successfully get client_id , len {} ", re);
                    Some(re)
                }
                Err(e) => {
                    error!("get client_id from db failed, error: {}", e);
                    None
                }
            }
        }
    }
}

pub async fn update_client_id(new_cfg: &str) -> Result<String> {
    let pool_get = SQLITE_POOL.get();
    match pool_get {
        None => {
            bail!("db not initialized");
        }
        Some(pool) => {
            let res = upsert_by_attribute(pool, "client_id", new_cfg).await;
            match res {
                Ok(re) => {
                    info!("Successfully update_client_id");
                    Ok(new_cfg.to_string())
                }
                Err(e) => {
                    bail!("save client_id failed, error: {}", e);
                }
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PromptListObj {
    id: i64,
    name: String,
}

pub async fn get_all_prompt_id_and_names() -> Result<Vec<PromptListObj>> {
    let pool_get = SQLITE_POOL.get();
    match pool_get {
        None => {
            bail!("db not initialized");
        }
        Some(pool) => match get_all_prompts(pool).await {
            Ok(raw_list) => {
                let res = raw_list
                    .iter()
                    .map(|item| PromptListObj {
                        id: item.id,
                        name: item.name.clone(),
                    })
                    .collect();
                Ok(res)
            }
            Err(e) => {
                bail!("get_all_prompts failed: {}", e);
            }
        },
    }
}

pub async fn get_a_prompt(id: i64) -> Result<PromptDBOut> {
    let pool_get = SQLITE_POOL.get();
    match pool_get {
        None => {
            bail!("db not initialized");
        }
        Some(pool) => {
            let res = get_prompt_by_id(pool, id).await;
            match res {
                Ok(re) => {
                    info!("Successfully update_client_id");
                    Ok(re)
                }
                Err(e) => {
                    bail!("save client_id failed, error: {}", e);
                }
            }
        }
    }
}

pub async fn add_prompt(prompt_pay_load: &PromptPayLoad) -> Result<i64> {
    let pool_get = SQLITE_POOL.get();
    match pool_get {
        None => {
            bail!("db not initialized");
        }
        Some(pool) => {
            if let Some(id_up) = prompt_pay_load.id {
                let res = update_prompt_by_id(
                    pool,
                    id_up,
                    &*prompt_pay_load.name,
                    &*prompt_pay_load.summary,
                    &*prompt_pay_load.content,
                )
                .await
                .map_err(|e| anyhow!("update_prompt_by_id failed: {}", e))?;
                Ok(res.id)
            } else {
                let res = insert_prompt(
                    pool,
                    &*prompt_pay_load.name,
                    &*prompt_pay_load.summary,
                    &*prompt_pay_load.content,
                )
                .await
                .map_err(|e| anyhow!("update_prompt_by_id failed: {}", e))?;
                Ok(res)
            }
        }
    }
}

pub async fn save_single_chat_message(
    msg: &str,
    conversation_id: &str,
    role: &str,
    system_prompt_id: i32,
) -> Result<i64> {
    let pool_get = SQLITE_POOL.get();
    match pool_get {
        None => {
            bail!("db not initialized");
        }
        Some(pool) => {
            match insert_chat_message(pool, conversation_id, msg, role, system_prompt_id).await {
                Ok(res) => Ok(res.message_id),
                Err(e) => {
                    bail!("save chat message failed, error: {}", e);
                }
            }
        }
    }
}

// option info step
// 1. get expiry_date_list
// 2. get option link
// 3. get option details by option symbol
async fn get_option_expiry_date_list(symbol: &str, ctx: QuoteContext) -> Vec<Date> {
    ctx.option_chain_expiry_date_list(symbol)
        .await
        .unwrap_or_else(|_| Vec::new())
}

async fn get_option_link(symbol: &str, date: Date, ctx: QuoteContext) -> Vec<StrikePriceInfo> {
    ctx.option_chain_info_by_date(symbol, date)
        .await
        .unwrap_or_else(|_| Vec::new())
}

async fn get_options_details(option_symbols: &Vec<String>, ctx: QuoteContext) -> Vec<OptionQuote> {
    ctx.option_quote(option_symbols)
        .await
        .unwrap_or_else(|err| {
            info!("get_options_details failed: {:?}", err);
            Vec::new()
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::sqlite::SqlitePoolOptions;
    /// 辅助函数：确保全局 SQLITE_POOL 已初始化并建表
    /// 注意：这里假设 SQLITE_POOL 是 once_cell::sync::OnceCell 或 std::sync::OnceLock
    async fn ensure_db_initialized() {
        if SQLITE_POOL.get().is_none() {
            let pool = SqlitePoolOptions::new()
                .max_connections(1) // ⚠️ 内存数据库必须限制连接数为1，否则数据会丢失
                .connect(":memory:")
                .await
                .expect("Failed to connect to test DB");

            sqlx::query(
                "CREATE TABLE IF NOT EXISTS prompts (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL UNIQUE,
                summary TEXT NOT NULL,
                content TEXT NOT NULL
            );",
            )
            .execute(&pool)
            .await
            .expect("Failed to create table");

            // 尝试设置全局变量。如果其他测试线程已经抢先设置，这里会返回 Err，我们直接忽略即可
            let _ = SQLITE_POOL.set(pool);
        }
    }

    #[tokio::test]
    async fn test_add_prompt_success() {
        ensure_db_initialized().await;

        // 使用时间戳或随机数确保 name 唯一，防止与其他测试用例冲突
        let unique_name = format!(
            "test_success_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis()
        );

        let payload = PromptPayLoad {
            id: None,
            name: unique_name,
            summary: "Test summary".to_string(),
            content: "Test content".to_string(),
        };

        let result = add_prompt(&payload).await;
        assert!(
            result.is_ok(),
            "add_prompt should succeed, got err: {:?}",
            result.err()
        );

        let id = result.unwrap();
        assert!(id > 0, "Returned ID should be positive");
    }

    #[tokio::test]
    async fn test_add_prompt_duplicate_name_fails() {
        ensure_db_initialized().await;

        let unique_name = format!(
            "test_duplicate_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis()
        );

        let payload = PromptPayLoad {
            id: None,
            name: unique_name,
            summary: "Summary".to_string(),
            content: "Content".to_string(),
        };

        // 第一次插入应该成功
        let res1 = add_prompt(&payload).await;
        assert!(res1.is_ok(), "First insert should succeed");

        // 第二次插入相同 name，应触发 UNIQUE 约束失败
        let res2 = add_prompt(&payload).await;
        assert!(res2.is_err(), "Second insert should fail on duplicate name");

        // 验证错误信息是否被 bail! 正确包装
        let err_msg = res2.unwrap_err().to_string();
        assert!(
            err_msg.contains("add_prompt failed"),
            "Error should be wrapped by bail!, got: {}",
            err_msg
        );
    }
}
