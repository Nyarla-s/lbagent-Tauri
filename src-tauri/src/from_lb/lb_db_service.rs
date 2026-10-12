use crate::db_init::initializer_sq::{create_all_tables, create_db, get_db_pool, SQLITE_POOL};

use log::{error, info};
use longbridge::fundamental::StockRatings;

use crate::db_init::initializer_sq::init_sqlite;

use crate::custom_err::apperror::AppError;
use crate::from_lb::lb_data_tools::{
    get_config, get_market, option_quote2option_quote_row, parse_financial_json,
    stock_rating2sub_stock_ratings_row, valuation_data2valuation_sum_row,
    valuation_metric_data2sub_valuation_row,
};
use crate::from_lb::lb_repo::{
    add_base_financial_data_batch, add_option_quote_batch, batch_insert_stock_sub_valuations,
    batch_insert_stock_sum_valuations, batch_insert_sub_stock_ratings, get_cfg_by_attribute,
    insert_cfg, upsert_by_attribute, BaseFinancialDataRow,
};
use log::LevelFilter;
use longbridge::fundamental::{FinancialReportKind, FinancialReportPeriod, ValuationData};
use longbridge::oauth::{OAuth, OAuthResult};
use longbridge::quote::{OptionQuote, StrikePriceInfo};
use longbridge::{oauth::OAuthBuilder, trade::TradeContext, Config, FundamentalContext};
use longbridge::{quote::QuoteContext, Market};
use serde::{Deserialize, Serialize};
use serde_json::to_string as to_json;
use sqlx::error::DatabaseError;
use sqlx::{Error, SqlitePool};
use std::str::FromStr;
use std::sync::{Arc, LazyLock, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};
use time::{Date, OffsetDateTime};
use tokio::sync::OnceCell;
use tokio::time::{sleep, Duration};

pub async fn save_option_details(details: &Vec<OptionQuote>) -> Result<u64, AppError> {
    info!("Saving option details");
    let pool_get = get_db_pool();
    Ok(add_option_quote_batch(&option_quote2option_quote_row(details), pool_get).await?)
}

pub async fn save_base_financial_data(data: &Vec<BaseFinancialDataRow>) -> Result<u64, AppError> {
    info!("Saving BaseFinancialData");
    let pool_get = get_db_pool();
    Ok(add_base_financial_data_batch(data, pool_get).await?)
}

pub async fn save_ratings_data(data: StockRatings, symbol: &str) -> Result<u64, AppError> {
    info!("Saving StockRatings");
    let pool_get = get_db_pool();
    let sub_ratings = stock_rating2sub_stock_ratings_row(data, symbol);
    Ok(batch_insert_sub_stock_ratings(pool_get, sub_ratings).await?)
}

pub async fn save_valuations_data(
    data: &ValuationData,
    symbol: &str,
) -> Result<(u64, u64), AppError> {
    let pool = get_db_pool();
    let sum_valuation = valuation_data2valuation_sum_row(data, symbol);
    let sub_valuation = valuation_metric_data2sub_valuation_row(data, symbol);
    let sum_res = batch_insert_stock_sum_valuations(pool, &sum_valuation).await?;
    let sub_res = batch_insert_stock_sub_valuations(pool, &sub_valuation).await?;
    Ok((sum_res, sub_res))
}

pub async fn get_single_stock_option_details(stock_symbol: String) -> Result<String, AppError> {
    let config = get_config()?;
    let market = get_market()?;

    let (ctx, _) = QuoteContext::new(config);
    let sb = format!("{}.{}", stock_symbol, market.to_string());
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

    let chunks = strike_symbol_list.chunks(500);
    info!("total chunks {}", chunks.len());
    let mut options_detail_list: Vec<OptionQuote> = Vec::new();
    for strike_symbol_chunk in chunks {
        let tmp = get_options_details(&strike_symbol_chunk.to_vec(), ctx.clone()).await;

        options_detail_list.extend(tmp);

        sleep(Duration::from_secs(20)).await;
    }

    // Serialize to JSON first, then move data into the spawned task to avoid cloning
    let json_result = to_json(&options_detail_list);
    tokio::spawn(async move {
        if let Err(e) = save_option_details(&options_detail_list).await {
            log::error!("Failed to save option details: {:?}", e);
        }
    });

    Ok(json_result?)
}

pub async fn get_single_stock_financial_report(
    stock_symbol: String,
    kind_str: String,
    period_str: String,
) -> Result<String, AppError> {
    let config = get_config()?;
    let market = get_market()?;
    let ctx = FundamentalContext::new(config);
    let sb = format!("{}.{}", stock_symbol, market.to_string());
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

    let fr = ctx.financial_report(sb.clone(), kind, period).await?;
    let obj_from_fr = parse_financial_json(
        &*fr.list.to_string(),
        &*sb,
        OffsetDateTime::now_utc().unix_timestamp(),
    )?;

    Ok(format!(
        "financial data saved {} rows ",
        save_base_financial_data(&obj_from_fr).await?
    ))
}

pub async fn get_single_stock_ratings(stock_symbol: String) -> Result<String, AppError> {
    let config = get_config()?;
    let market = get_market()?;
    let ctx = FundamentalContext::new(config);

    let sb = format!("{}.{}", stock_symbol, market.to_string());

    let res = ctx.ratings(&sb).await?;

    Ok(format!(
        "get single {} ratings success total {}",
        stock_symbol,
        save_ratings_data(res, &*stock_symbol).await?
    ))
}

// #[napi(js_name = "get_single_stock_valuation")]
pub async fn get_single_stock_valuation(stock_symbol: String) -> Result<String, AppError> {
    let config = get_config()?;
    let market = get_market()?;
    let ctx = FundamentalContext::new(config.clone());
    let sb = format!("{}.{}", stock_symbol, market.to_string());
    let resp = ctx.valuation(&sb).await?;

    // info!("{}", to_json(&res).unwrap());
    // 卧槽开眼了为什么这也能报错
    // let res: ValuationData = serde_json::from_str(&*serde_json::to_string(&res).unwrap()).unwrap();
    let res = save_valuations_data(&resp, &*stock_symbol).await?;
    Ok(format!(
        "valuation saved {} , sub valuation saved {}",
        res.0, res.1
    ))
}

pub async fn save_login_client_id(id: &str) -> Result<String, AppError> {
    let pool = get_db_pool();
    let _ = insert_cfg(pool, "client_id", id).await?;
    Ok(id.to_string())
}

pub async fn get_stored_client_id() -> Result<Option<String>, AppError> {
    let pool = get_db_pool();
    Ok(get_cfg_by_attribute(pool, "client_id").await?)
}

pub async fn update_client_id(new_cfg: &str) -> Result<String, AppError> {
    let pool = get_db_pool();
    let _ = upsert_by_attribute(pool, "client_id", new_cfg).await?;
    Ok(new_cfg.to_string())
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
}
