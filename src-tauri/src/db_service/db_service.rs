use crate::db_init::initializer_sq::{SQLITE_POOL, create_all_tables, create_db};
use crate::repo::sqlite_repo::{
    BaseFinancialDataRow, add_base_financial_data_batch, add_option_quote_batch,
    batch_insert_stock_ratings, batch_insert_stock_sub_valuations,
    batch_insert_stock_sum_valuations, batch_insert_sub_stock_ratings,
};
use crate::tool::common_tool::{
    option_quote2option_quote_row, stock_rating2sub_stock_ratings_row,
    valuation_data2valuation_sum_row, valuation_metric_data2sub_valuation_row,
};
use anyhow::{Result, bail};
use log::{error, info};
use longbridge::fundamental::{StockRatings, ValuationData};
use longbridge::quote::OptionQuote;

pub async fn start_db() -> Result<String> {
    println!("Starting DB ...");
    let _ = create_db().await;
    create_all_tables().await
}

pub async fn save_option_details(details: &Vec<OptionQuote>) -> Result<u64> {
    println!("Saving option details");
    let pool_get = SQLITE_POOL.get();
    match pool_get {
        None => {
            bail!("db not initialized");
        }
        Some(pool) => {
            let res = add_option_quote_batch(&option_quote2option_quote_row(details), pool).await;
            match res {
                Ok(re) => {
                    println!("Successfully added option quote , len {} ", re);
                    Ok(re)
                }
                Err(e) => {
                    bail!("add option quote failed, error: {}", e);
                }
            }
        }
    }
}

pub async fn save_base_financial_data(data: &Vec<BaseFinancialDataRow>) -> Result<u64> {
    println!("Saving BaseFinancialData");
    let pool_get = SQLITE_POOL.get();
    match pool_get {
        None => {
            bail!("db not initialized");
        }
        Some(pool) => {
            let res = add_base_financial_data_batch(data, pool).await;
            match res {
                Ok(re) => {
                    println!("Successfully base financial data , len {} ", re);
                    Ok(re)
                }
                Err(e) => {
                    bail!("save base financial data, error: {}", e);
                }
            }
        }
    }
}

pub async fn save_ratings_data(data: StockRatings, symbol: &str) -> Result<u64> {
    println!("Saving StockRatings");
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
                    println!("Successfully sub_stock_ratings , len {} ", re);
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
