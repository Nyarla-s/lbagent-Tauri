use crate::tool::common_tool::{extract_fiscal_info, json_value2string, kind_to_str};
use longbridge::fundamental::{FinancialReportKind, StockRatings};
use longbridge::quote::OptionQuote;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{Execute, FromRow, Pool, QueryBuilder, Sqlite, SqlitePool};
use time::format_description::well_known::Rfc3339;
use time::{Date, OffsetDateTime};

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct OptionQuoteRow {
    pub id: Option<i64>,
    /// Security code
    pub symbol: String,
    /// Latest price
    pub last_done: String,
    /// Yesterday's close
    pub prev_close: String,
    /// Open
    pub open: String,
    /// High
    pub high: String,
    /// Low
    pub low: String,
    /// Time of latest price
    #[serde(with = "time::serde::rfc3339")]
    pub timestamp: OffsetDateTime,
    /// Volume
    pub volume: i64,
    /// Turnover
    pub turnover: String,
    /// Security trading status
    pub trade_status: String,
    /// Implied volatility
    pub implied_volatility: String,
    /// Number of open positions
    pub open_interest: i64,
    /// Exprity date
    pub expiry_date: Date,
    /// Strike price
    pub strike_price: String,
    /// Contract multiplier
    pub contract_multiplier: String,
    /// Option type
    pub contract_type: String,
    /// Contract size
    pub contract_size: String,
    /// Option direction
    pub direction: String,
    /// Underlying security historical volatility of the option
    pub historical_volatility: String,
    /// Underlying security symbol of the option
    pub underlying_symbol: String,
}

pub async fn add_option_quote_batch(
    quotes: &Vec<OptionQuoteRow>,
    pool: &Pool<Sqlite>,
) -> Result<u64, sqlx::Error> {
    let len = quotes.len();
    let mut qb = QueryBuilder::<Sqlite>::new(
        r#"
        INSERT INTO option_quote (
            symbol,
            last_done,
            prev_close,
            open,
            high,
            low,
            timestamp,
            volume,
            turnover,
            trade_status,
            implied_volatility,
            open_interest,
            expiry_date,
            strike_price,
            contract_multiplier,
            contract_type,
            contract_size,
            direction,
            historical_volatility,
            underlying_symbol,
            update_time
        ) "#,
    );

    let update_time = OffsetDateTime::now_utc()
        .format(&Rfc3339)
        .unwrap_or_else(|_| OffsetDateTime::now_utc().to_string());

    qb.push_values(quotes, |mut b, row| {
        b.push_bind(row.symbol.clone())
            .push_bind(row.last_done.to_string())
            .push_bind(row.prev_close.to_string())
            .push_bind(row.open.to_string())
            .push_bind(row.high.to_string())
            .push_bind(row.low.to_string())
            .push_bind(
                row.timestamp
                    .format(&Rfc3339)
                    .unwrap_or(update_time.clone()),
            )
            .push_bind(row.volume.to_string())
            .push_bind(row.turnover.to_string())
            .push_bind(&row.trade_status)
            .push_bind(row.implied_volatility.to_string())
            .push_bind(row.open_interest)
            .push_bind(row.expiry_date.to_string())
            .push_bind(row.strike_price.to_string())
            .push_bind(row.contract_multiplier.to_string())
            .push_bind(&row.contract_type)
            .push_bind(row.contract_size.to_string())
            .push_bind(&row.direction)
            .push_bind(row.historical_volatility.to_string())
            .push_bind(&row.underlying_symbol)
            .push_bind(update_time.clone());
    });
    qb.build().execute(pool).await?;
    Ok(len as u64)
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, sqlx::FromRow)]
pub struct BaseFinancialDataRow {
    pub symbol: String,

    /// 保存时间戳，建议使用毫秒或秒，但必须统一
    pub save_time: i64,

    /// 类别：bs、cf、is 等
    pub kind: String,

    /// 指标字段
    pub indicator: String,

    /// 行业排名
    pub industry_ranking: Option<String>,

    /// 货币
    pub currency: Option<String>,

    /// 报告期标签，例如：FY 2024
    pub period: String,

    /// 财政年度
    pub year: Option<i32>,

    pub quarter_str: Option<String>,

    /// 报告期结束时间
    pub fp_end: Option<String>,

    /// 报告值，以字符串保存，避免浮点数精度丢失
    pub value: Option<String>,

    /// 比率值，以字符串保存，避免浮点数精度丢失
    pub ratio: Option<String>,

    /// 比率值是否为百分比
    pub percent: bool,

    /// 同比增长率，以字符串保存，避免浮点数精度丢失
    pub yoy: Option<String>,
}

pub async fn add_base_financial_data_batch(
    data: &[BaseFinancialDataRow],
    pool: &Pool<Sqlite>,
) -> Result<u64, sqlx::Error> {
    if data.is_empty() {
        return Ok(0);
    }
    let len = data.len();
    let mut tx = pool.begin().await?;
    let mut qb = QueryBuilder::<Sqlite>::new(
        r#"INSERT INTO base_financial_data (symbol, save_time, kind, indicator,
        industry_ranking, currency, period, year, quarter_str, fp_end, value, ratio, percent, yoy) "#,
    );
    qb.push_values(data, |mut b, item| {
        b.push_bind(&item.symbol)
            .push_bind(item.save_time)
            .push_bind(&item.kind)
            .push_bind(&item.indicator)
            .push_bind(&item.industry_ranking)
            .push_bind(&item.currency)
            .push_bind(&item.period)
            .push_bind(item.year)
            .push_bind(&item.quarter_str)
            .push_bind(&item.fp_end)
            .push_bind(item.value.as_ref().map(|x| x.to_string()))
            .push_bind(item.ratio.as_ref().map(|x| x.to_string()))
            .push_bind(item.percent as i64)
            .push_bind(item.yoy.as_ref().map(|x| x.to_string()));
    });
    qb.build().execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(len as u64)
}

pub async fn find_base_financial_data_by_symbol_year(
    pool: &Pool<Sqlite>,
    symbol: &str,
    year: i32,
    quarter_str: Option<&str>,
    kind: Option<FinancialReportKind>,
) -> Result<Vec<BaseFinancialDataRow>, sqlx::Error> {
    let mut query_builder: QueryBuilder<Sqlite> = QueryBuilder::new(
        r#"
            SELECT
   *
            FROM base_financial_data
            WHERE symbol =
            "#,
    );

    query_builder.push_bind(symbol);

    query_builder.push(" AND year = ");
    query_builder.push_bind(year);

    if let Some(quarter_str) = quarter_str {
        query_builder.push(" AND quarter_str = ");
        query_builder.push_bind(quarter_str);
    }

    if let Some(kind) = kind {
        if kind != FinancialReportKind::All {
            query_builder.push(" AND kind = ");
            query_builder.push_bind(kind_to_str(&kind));
        }
    }

    let rows = query_builder
        .build_query_as::<BaseFinancialDataRow>()
        .fetch_all(pool)
        .await?;

    Ok(rows)
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct StockRatingsRow {
    /// symbol TEXT NOT NULL
    pub symbol: String,
    /// report_period INTEGER  （作为主键的一部分，使用 i64）
    pub report_period: i32,
    /// 匹配 Fiscal Year 2026 Q1 的 2026 之后的部分
    pub report_period_str: String,
    /// Scale display name
    #[serde(default)]
    pub scale_txt_name: String,
    /// Report period display text
    #[serde(default)]
    pub report_period_txt: String,
    /// Composite score (may be int, float, or null)
    #[serde(default)]
    pub multi_score: String,
    /// Composite score letter grade
    #[serde(default)]
    pub multi_letter: String,
    /// Score change vs previous period
    #[serde(default)]
    pub multi_score_change: i32,
    /// Industry name
    #[serde(default)]
    pub industry_name: String,
    /// Industry rank (may be int or null)
    #[serde(default)]
    pub industry_rank: String,
    /// Total securities in the industry
    #[serde(default)]
    pub industry_total: String,
    /// Industry mean score
    #[serde(default)]
    pub industry_mean_score: String,
    /// Industry median score
    #[serde(default)]
    pub industry_median_score: String,
}

/// 核心逻辑：接收 symbol 和 Vec<StockRatings> 并批量插入
pub async fn batch_insert_stock_ratings(
    pool: &Pool<Sqlite>,
    symbol: String,
    data_list: Vec<StockRatings>,
) -> Result<u64, sqlx::Error> {
    // 1. 创建一个事务。在 SQLx 中，使用 Transaction 可以显著提高批量插入性能并保证原子性
    let mut tx = pool.begin().await?;

    let len = data_list.len();

    for data in data_list {
        let period = extract_fiscal_info(data.report_period_txt.as_str()).unwrap_or_default();
        // 2. 将原始数据结构转换为数据库存表结构
        let row = StockRatingsRow {
            symbol: symbol.clone(),     // 使用传入的统一 symbol
            report_period: period.year, // 这里需要根据你的逻辑处理 report_period 的计算或转换
            report_period_str: period.quarter_str,
            scale_txt_name: data.scale_txt_name,
            report_period_txt: data.report_period_txt,
            multi_score: json_value2string(data.multi_score),
            multi_letter: data.multi_letter,
            multi_score_change: data.multi_score_change,
            industry_name: data.industry_name,
            industry_rank: json_value2string(data.industry_rank),
            industry_total: json_value2string(data.industry_total),
            industry_mean_score: json_value2string(data.industry_mean_score),
            industry_median_score: json_value2string(data.industry_median_score),
        };

        // 3. 执行插入操作
        // 注意：这里使用的是 SQLx 的宏，如果字段很多，建议手动写出参数映射
        sqlx::query!(
            r#"
            INSERT INTO stock_ratings (
                symbol, report_period, report_period_str,scale_txt_name, report_period_txt,
                multi_score, multi_letter, multi_score_change,
                industry_name, industry_rank, industry_total,
                industry_mean_score, industry_median_score
            ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
            "#,
            row.symbol,
            row.report_period,
            row.report_period_str,
            row.scale_txt_name,
            row.report_period_txt,
            row.multi_score,
            row.multi_letter,
            row.multi_score_change,
            row.industry_name,
            row.industry_rank,
            row.industry_total,
            row.industry_mean_score,
            row.industry_median_score,
        )
            .execute(&mut *tx)
            .await?;
    }

    // 4. 提交事务
    tx.commit().await?;
    Ok(len as u64)
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct SubStockRatingsRow {
    /// 对应的stock rating 格式 symbol_reportperiodyear_reportperiodstr
    pub stock_rating_key: String,

    /// RatingCategory kind
    pub rating_type: i32,

    /// RatingIndicator name
    pub indicator_name: String,

    /// RatingIndicator score
    #[serde(default)]
    pub indicator_score: String,

    /// RatingIndicator Letter
    #[serde(default)]
    pub indicator_letter: String,

    /// RatingLeafIndicator name
    pub sub_indicator_name: String,

    /// RatingLeafIndicator value
    #[serde(default)]
    pub sub_indicator_value: String,

    /// RatingLeafIndicator value_type  hint, e.g. `"percent"`
    #[serde(default)]
    pub sub_indicator_value_type: String,

    #[serde(default)]
    pub sub_indicator_score: String,
    /// Letter grade
    #[serde(default)]
    pub sub_indicator_letter: String,
}

pub async fn batch_insert_sub_stock_ratings(
    pool: &Pool<Sqlite>,
    sub_ratings: Vec<SubStockRatingsRow>,
) -> Result<u64, sqlx::Error> {
    let len = sub_ratings.len();
    let mut query_builder: QueryBuilder<Sqlite> = QueryBuilder::new(
        "INSERT INTO sub_stock_ratings (
            stock_rating_key,
            rating_type,
            indicator_name,
            indicator_score,
            indicator_letter,
            sub_indicator_name,
            sub_indicator_value,
            sub_indicator_value_type,
            sub_indicator_score,
            sub_indicator_letter
        ) ",
    );

    query_builder.push_values(sub_ratings, |mut b, row| {
        b.push_bind(row.stock_rating_key)
            .push_bind(row.rating_type)
            .push_bind(row.indicator_name)
            .push_bind(row.indicator_score)
            .push_bind(row.indicator_letter)
            .push_bind(row.sub_indicator_name)
            .push_bind(row.sub_indicator_value)
            .push_bind(row.sub_indicator_value_type)
            .push_bind(row.sub_indicator_score)
            .push_bind(row.sub_indicator_letter);
    });

    let query = query_builder.build();
    query.execute(pool).await?;
    Ok(len as u64)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValuationSumRow {
    pub symbol: String,
    // pe、pb、ps、dvd_yld
    pub kind: String,
    // save time
    pub timestamp: OffsetDateTime,

    pub high_value: Option<Decimal>,
    pub middle_value: Option<Decimal>,
    pub low_value: Option<Decimal>,

    pub desc: String,
}

pub async fn batch_insert_stock_sum_valuations(
    pool: &Pool<Sqlite>,
    data_list: &Vec<ValuationSumRow>,
) -> Result<u64, sqlx::Error> {
    if data_list.is_empty() {
        return Ok(0);
    }

    let mut total_rows_affected = 0;

    for chunk in data_list.chunks(100) {
        let mut query_builder: QueryBuilder<Sqlite> = QueryBuilder::new(
            "INSERT INTO valuation_sum_row (symbol, kind, timestamp, high_value, middle_value, low_value, desc) ",
        );

        query_builder.push_values(chunk, |mut b, row| {
            b.push_bind(row.symbol.clone())
                .push_bind(row.kind.clone())
                // 需要 Cargo.toml 中为 sqlx 开启了 "time" feature
                .push_bind(row.timestamp)
                .push_bind(row.high_value.map(|v| v.to_string()))
                .push_bind(row.middle_value.map(|v| v.to_string()))
                .push_bind(row.low_value.map(|v| v.to_string()))
                .push_bind(row.desc.clone());
        });

        let query = query_builder.build();
        let result = query.execute(pool).await?;
        total_rows_affected += result.rows_affected();
    }

    Ok(total_rows_affected)
}

pub struct SubValuationSumRow {
    pub symbol: String,
    // pe、pb、ps、dvd_yld
    pub kind: String,

    pub timestamp: OffsetDateTime,

    pub value: Option<Decimal>,
}

pub async fn batch_insert_stock_sub_valuations(
    pool: &Pool<Sqlite>,
    data_list: &Vec<SubValuationSumRow>,
) -> Result<u64, sqlx::Error> {
    if data_list.is_empty() {
        return Ok(0);
    }

    let mut total_rows_affected = 0;

    // 表结构有 4 个字段，每次插入 100 条（共 400 个参数），在 SQLite 限制范围内
    for chunk in data_list.chunks(100) {
        let mut query_builder: QueryBuilder<Sqlite> =
            QueryBuilder::new("INSERT INTO sub_valuation (symbol, kind, timestamp, low_value) ");

        query_builder.push_values(chunk, |mut b, row| {
            b.push_bind(row.symbol.clone())
                .push_bind(row.kind.clone())
                // `sqlx` 开启 `time` feature 后，会自动将 OffsetDateTime 序列化为符合 SQLite 的 TEXT 格式
                .push_bind(row.timestamp)
                // 将 Option<Decimal> 转为 Option<String> 以适配表中的 TEXT 类型
                .push_bind(row.value.map(|v| v.to_string()));
        });

        // 【可选：处理主键冲突】
        // 由于表存在 PRIMARY KEY (symbol, kind, timestamp)，批量插入可能遇到重复数据。
        // 如果遇到重复数据时需要**更新 low_value**，请取消下面这行的注释：
        // query_builder.push(" ON CONFLICT(symbol, kind, timestamp) DO UPDATE SET value = excluded.low_value");

        // 如果遇到重复数据时需要**忽略不插入**，请取消下面这行的注释：
        // query_builder.push(" ON CONFLICT(symbol, kind, timestamp) DO NOTHING");

        let query = query_builder.build();
        let result = query.execute(pool).await?;
        total_rows_affected += result.rows_affected();
    }

    Ok(total_rows_affected)
}

/// 允许的排序字段 (防止 SQL 注入，并明确类型)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptionQuoteSortField {
    Id,         // i64
    Volume,     // i64
    Timestamp,  // String (RFC3339)
    ExpiryDate, // String (YYYY-MM-DD)
}

impl OptionQuoteSortField {
    fn as_str(&self) -> &'static str {
        match self {
            OptionQuoteSortField::Id => "id",
            OptionQuoteSortField::Volume => "volume",
            OptionQuoteSortField::Timestamp => "timestamp",
            OptionQuoteSortField::ExpiryDate => "expiry_date",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortOrder {
    Asc,
    Desc,
}

/// 动态查询过滤条件
pub struct OptionQuoteFilter<'a> {
    pub symbol: Option<&'a str>,
    pub expiry_date: Option<Date>,
    pub trade_status: Option<&'a str>,
    pub underlying_symbol: Option<&'a str>,
    pub direction: Option<&'a str>,

    pub sort_field: OptionQuoteSortField,
    pub sort_order: SortOrder,

    /// 游标：JSON 字符串，首页传 None
    pub cursor: Option<String>,
    pub limit: Option<i64>,
}

impl<'a> Default for OptionQuoteFilter<'a> {
    fn default() -> Self {
        Self {
            symbol: None,
            expiry_date: None,
            trade_status: None,
            underlying_symbol: None,
            direction: None,
            sort_field: OptionQuoteSortField::Id,
            sort_order: SortOrder::Desc, // 默认按 ID 倒序 (最新入库的在前)
            cursor: None,
            limit: Some(100),
        }
    }
}

/// 内部使用的游标载荷 (序列化为 JSON 传给前端)
#[derive(Debug, Serialize, Deserialize)]
struct CursorPayload {
    v_int: Option<i64>,
    v_str: Option<String>,
    id: Option<i64>,
}

/// 通用分页结果 (复用之前的设计)
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PaginatedResult<T> {
    pub items: Vec<T>,
    pub total: i64,
    pub page_size: i64,
    pub current_page: i64,
    pub total_pages: i64,
    pub has_next: bool,
    pub has_prev: bool,
}

impl<T> PaginatedResult<T> {
    pub fn new(items: Vec<T>, total: i64, page_size: i64, current_page: i64) -> Self {
        let safe_page_size = if page_size <= 0 { 20 } else { page_size };
        let total_pages = if total == 0 {
            0
        } else {
            (total + safe_page_size - 1) / safe_page_size
        };

        Self {
            items,
            total,
            page_size: safe_page_size,
            current_page,
            total_pages,
            has_next: current_page < total_pages,
            has_prev: current_page > 1,
        }
    }
}

/// 游标分页结果
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CursorPaginatedResult<T> {
    pub items: Vec<T>,
    /// 下一页的游标 (JSON 字符串)
    pub next_cursor: Option<String>,
    pub has_next: bool,
}

// ==========================================
// 2. 核心查询逻辑
// ==========================================

const MAX_QUERY_LIMIT: i64 = 1000;

pub async fn query_option_quotes_paginated(
    pool: &Pool<Sqlite>,
    filter: OptionQuoteFilter<'_>,
) -> Result<CursorPaginatedResult<OptionQuoteRow>, sqlx::Error> {
    let safe_limit = filter.limit.unwrap_or(100).min(MAX_QUERY_LIMIT);
    let fetch_limit = safe_limit + 1; // N+1 策略

    let mut builder: QueryBuilder<Sqlite> = QueryBuilder::new(
        "SELECT id, symbol, last_done, prev_close, open, high, low,
                timestamp, volume, turnover, trade_status, implied_volatility,
                open_interest, expiry_date, strike_price, contract_multiplier,
                contract_type, contract_size, direction, historical_volatility,
                underlying_symbol
         FROM option_quote",
    );

    let mut conditions = 0;
    let mut push_and = |b: &mut QueryBuilder<Sqlite>| {
        if conditions == 0 {
            b.push(" WHERE ");
        } else {
            b.push(" AND ");
        }
        conditions += 1;
    };

    // 1. 拼接业务 WHERE 条件
    if let Some(v) = filter.symbol {
        push_and(&mut builder);
        builder.push("symbol = ").push_bind(v);
    }
    if let Some(v) = filter.expiry_date {
        push_and(&mut builder);
        builder.push("expiry_date = ").push_bind(v.to_string());
    }
    if let Some(v) = filter.trade_status {
        push_and(&mut builder);
        builder.push("trade_status = ").push_bind(v);
    }
    if let Some(v) = filter.underlying_symbol {
        push_and(&mut builder);
        builder.push("underlying_symbol = ").push_bind(v);
    }
    if let Some(v) = filter.direction {
        push_and(&mut builder);
        builder.push("direction = ").push_bind(v);
    }

    // 2. 解析游标并拼接 Keyset 条件
    if let Some(cursor_str) = &filter.cursor {
        if let Ok(cursor) = serde_json::from_str::<CursorPayload>(cursor_str) {
            push_and(&mut builder);
            apply_cursor_condition_option_quote(
                &mut builder,
                &filter.sort_field,
                filter.sort_order,
                &cursor,
            );
        }
    }

    // 3. 拼接 ORDER BY 和 LIMIT
    let sort_col = filter.sort_field.as_str();
    let order_dir = match filter.sort_order {
        SortOrder::Asc => "ASC",
        SortOrder::Desc => "DESC",
    };

    if !matches!(filter.sort_field, OptionQuoteSortField::Id) {
        builder.push(format!(
            " ORDER BY {} {}, id {}",
            sort_col, order_dir, order_dir
        ));
    } else {
        builder.push(format!(" ORDER BY id {}", order_dir));
    }

    builder.push(" LIMIT ").push_bind(fetch_limit);

    // 4. 执行查询
    let mut rows = builder
        .build_query_as::<OptionQuoteRow>()
        .fetch_all(pool)
        .await?;

    // 5. 处理 N+1 结果
    let has_next = rows.len() as i64 > safe_limit;
    if has_next {
        rows.pop();
    }

    // 6. 生成下一页游标
    let next_cursor = if has_next {
        rows.last()
            .map(|row| build_cursor_payload_for_option(row, filter.sort_field))
    } else {
        None
    };

    Ok(CursorPaginatedResult {
        items: rows,
        next_cursor,
        has_next,
    })
}

// ==========================================
// 3. 辅助函数：游标条件拼接与生成
// ==========================================

/// 动态拼接 Keyset 游标条件
fn apply_cursor_condition_option_quote(
    builder: &mut QueryBuilder<Sqlite>,
    field: &OptionQuoteSortField,
    order: SortOrder,
    cursor: &CursorPayload,
) {
    let (op_main, op_id) = match order {
        SortOrder::Asc => (">", ">"),
        SortOrder::Desc => ("<", "<"),
    };

    if matches!(field, OptionQuoteSortField::Id) {
        // 如果排序字段就是 ID，直接简化为 id > ? 或 id < ?
        builder.push("id ").push(op_id).push_bind(cursor.id);
    } else {
        // 复合条件: (field < ? OR (field = ? AND id < ?))
        let col = field.as_str();
        builder.push("(");

        // field < ?
        builder.push(col).push(format!(" {} ", op_main));
        bind_cursor_value_option_quote(builder, field, cursor);

        // OR (field = ? AND id < ?)
        builder.push(format!(" OR ({} = ", col));
        bind_cursor_value_option_quote(builder, field, cursor);
        builder
            .push(format!(" AND id {} ", op_id))
            .push_bind(cursor.id);

        builder.push("))");
    }
}

/// 根据字段类型绑定游标值
fn bind_cursor_value_option_quote(
    builder: &mut QueryBuilder<Sqlite>,
    field: &OptionQuoteSortField,
    cursor: &CursorPayload,
) {
    match field {
        OptionQuoteSortField::Volume => builder.push_bind(cursor.v_int.unwrap_or(0)),
        OptionQuoteSortField::Timestamp | OptionQuoteSortField::ExpiryDate => {
            builder.push_bind(cursor.v_str.clone().unwrap_or_default())
        }
        OptionQuoteSortField::Id => unreachable!(),
    };
}

/// 从查询结果行中提取游标载荷并序列化
fn build_cursor_payload_for_option(row: &OptionQuoteRow, field: OptionQuoteSortField) -> String {
    let payload = match field {
        OptionQuoteSortField::Id => CursorPayload {
            v_int: None,
            v_str: None,
            id: row.id,
        },
        OptionQuoteSortField::Volume => CursorPayload {
            v_int: Some(row.volume),
            v_str: None,
            id: row.id,
        },
        OptionQuoteSortField::Timestamp => CursorPayload {
            v_int: None,
            v_str: Some(row.timestamp.to_string()),
            id: row.id,
        },
        OptionQuoteSortField::ExpiryDate => CursorPayload {
            v_int: None,
            v_str: Some(row.expiry_date.to_string()),
            id: row.id,
        },
    };
    serde_json::to_string(&payload).unwrap_or_default()
}

/// 查询过滤器
pub struct StockRatingsFilter<'a> {
    /// 必选条件：股票代码
    pub symbol: &'a str,
    /// 可选条件：财报周期 (如 20240331)
    pub report_period: Option<i32>,
    /// 可选条件：财报周期字符串 (如 "2024 Q1")
    pub report_period_str: Option<&'a str>,
    /// 当前页码 (从 1 开始，默认 1)
    pub page: Option<i64>,
    /// 每页大小 (默认 20，最大 100)
    pub page_size: Option<i64>,
}

// ==========================================
// 2. 查询逻辑
// ==========================================

/// 单次查询允许的最大返回条数
const MAX_PAGE_SIZE: i64 = 100;

/// 辅助函数：动态拼接 WHERE 子句 (供 Count 和 Data 查询复用)
fn where_clauses_stock_rating<'a>(
    builder: &mut QueryBuilder<'a, Sqlite>,
    filter: &StockRatingsFilter<'a>,
) {
    // symbol 是必选的，直接作为第一个条件
    builder.push(" WHERE symbol = ").push_bind(filter.symbol);

    if let Some(period) = filter.report_period {
        builder.push(" AND report_period = ").push_bind(period);
    }
    if let Some(period_str) = filter.report_period_str {
        builder
            .push(" AND report_period_str = ")
            .push_bind(period_str);
    }
}

/// 执行分页查询
pub async fn query_stock_ratings_paginated(
    pool: &Pool<Sqlite>,
    filter: StockRatingsFilter<'_>,
) -> Result<PaginatedResult<StockRatingsRow>, sqlx::Error> {
    // 1. 处理分页参数
    let page_size = filter.page_size.unwrap_or(20).min(MAX_PAGE_SIZE).max(1);
    let current_page = filter.page.unwrap_or(1).max(1);
    let offset = (current_page - 1) * page_size;

    // 2. 执行 COUNT 查询获取总数
    let mut count_builder = QueryBuilder::new("SELECT COUNT(*) FROM stock_ratings");
    where_clauses_stock_rating(&mut count_builder, &filter);

    let total: (i64,) = count_builder.build_query_as().fetch_one(pool).await?;
    let total_count = total.0;

    // 如果总数为 0，直接返回空结果，避免执行无意义的数据查询
    if total_count == 0 {
        return Ok(PaginatedResult::new(Vec::new(), 0, page_size, current_page));
    }

    // 3. 执行数据查询
    let mut data_builder = QueryBuilder::new(
        "SELECT
            symbol, report_period, report_period_str, scale_txt_name,
            report_period_txt, multi_score, multi_letter, multi_score_change,
            industry_name, industry_rank, industry_total, industry_mean_score,
            industry_median_score
         FROM stock_ratings",
    );

    where_clauses_stock_rating(&mut data_builder, &filter);

    // 默认按 report_period 降序排列 (最新的财报在前面)
    data_builder
        .push(" ORDER BY report_period DESC LIMIT ")
        .push_bind(page_size)
        .push(" OFFSET ")
        .push_bind(offset);

    let items = data_builder
        .build_query_as::<StockRatingsRow>()
        .fetch_all(pool)
        .await?;

    // 4. 组装返回结果
    Ok(PaginatedResult::new(
        items,
        total_count,
        page_size,
        current_page,
    ))
}

pub struct BaseFinancialDataFilter<'a> {
    /// 必选条件：股票代码
    pub symbol: &'a str,
    /// 可选条件：保存时间戳
    pub fp_end: Option<i64>,
    /// 可选条件：类别 (bs, cf, is 等)
    pub kind: Option<&'a str>,
    /// 可选条件：指标字段
    pub indicator: Option<&'a str>,

    /// 当前页码 (从 1 开始，默认 1)
    pub page: Option<i64>,
    /// 每页大小 (默认 20，最大 100)
    pub page_size: Option<i64>,
}

/// 辅助函数：动态拼接 WHERE 子句
/// 【关键点】：显式声明生命周期 'a，解决 QueryBuilder 借用 &str 时的生命周期报错
fn where_clauses_base_financial<'a>(
    builder: &mut QueryBuilder<'a, Sqlite>,
    filter: &BaseFinancialDataFilter<'a>,
) {
    // symbol 是必选的，直接作为第一个条件
    builder.push(" WHERE symbol = ").push_bind(filter.symbol);

    if let Some(fp_end) = filter.fp_end {
        builder.push(" AND fp_end = ").push_bind(fp_end);
    }
    if let Some(kind) = filter.kind {
        builder.push(" AND kind = ").push_bind(kind);
    }
    if let Some(indicator) = filter.indicator {
        builder.push(" AND indicator = ").push_bind(indicator);
    }
}

/// 执行带分页的财务数据查询
pub async fn query_base_financial_data_paginated(
    pool: &Pool<Sqlite>,
    filter: BaseFinancialDataFilter<'_>,
) -> Result<PaginatedResult<BaseFinancialDataRow>, sqlx::Error> {
    // 1. 处理分页参数边界
    let page_size = filter.page_size.unwrap_or(20).min(MAX_PAGE_SIZE).max(1);
    let current_page = filter.page.unwrap_or(1).max(1);
    let offset = (current_page - 1) * page_size;

    // 2. 执行 COUNT 查询获取总数
    let mut count_builder = QueryBuilder::new("SELECT COUNT(*) FROM base_financial_data");
    where_clauses_base_financial(&mut count_builder, &filter);

    let total: (i64,) = count_builder.build_query_as().fetch_one(pool).await?;
    let total_count = total.0;

    // 提前返回：如果总数为 0，直接返回空结果，省去数据查询的开销
    if total_count == 0 {
        return Ok(PaginatedResult::new(Vec::new(), 0, page_size, current_page));
    }

    // 3. 执行数据查询
    let mut data_builder = QueryBuilder::new(
        "SELECT
            symbol, save_time, kind, indicator, industry_ranking, currency,
            period, year, quarter_str, fp_end, value, ratio, percent, yoy
         FROM base_financial_data",
    );

    where_clauses_base_financial(&mut data_builder, &filter);

    // 默认按 save_time 降序排列 (最新保存/更新的数据在前)
    data_builder
        .push(" ORDER BY save_time DESC LIMIT ")
        .push_bind(page_size)
        .push(" OFFSET ")
        .push_bind(offset);

    let items = data_builder
        .build_query_as::<BaseFinancialDataRow>()
        .fetch_all(pool)
        .await?;

    // 4. 组装返回结果
    Ok(PaginatedResult::new(
        items,
        total_count,
        page_size,
        current_page,
    ))
}

/// 查询过滤器
pub struct SubStockRatingsFilter<'a> {
    /// 必选条件：关联的主评级 Key
    pub stock_rating_key: &'a str,
    /// 可选条件：评级类别 (如 1=盈利能力, 2=成长能力 等)
    pub rating_type: Option<i32>,
    /// 可选条件：主指标名称 (如 "Profitability", "Growth")
    pub indicator_name: Option<&'a str>,

    /// 当前页码 (从 1 开始，默认 1)
    pub page: Option<i64>,
    /// 每页大小 (默认 20，最大 100)
    pub page_size: Option<i64>,
}

/// 辅助函数：动态拼接 WHERE 子句
/// 【关键点】：显式声明生命周期 'a，解决 QueryBuilder 借用 &str 时的生命周期报错
fn where_clauses_sub_stock_rating<'a>(
    builder: &mut QueryBuilder<'a, Sqlite>,
    filter: &SubStockRatingsFilter<'a>,
) {
    // stock_rating_key 是必选的，直接作为第一个条件
    builder
        .push(" WHERE stock_rating_key = ")
        .push_bind(filter.stock_rating_key);

    if let Some(r_type) = filter.rating_type {
        builder.push(" AND rating_type = ").push_bind(r_type);
    }
    if let Some(ind_name) = filter.indicator_name {
        builder.push(" AND indicator_name = ").push_bind(ind_name);
    }
}

/// 执行带分页的子指标查询
pub async fn query_sub_stock_ratings_paginated(
    pool: &Pool<Sqlite>,
    filter: SubStockRatingsFilter<'_>,
) -> Result<PaginatedResult<SubStockRatingsRow>, sqlx::Error> {
    // 1. 处理分页参数边界
    let page_size = filter.page_size.unwrap_or(20).min(MAX_PAGE_SIZE).max(1);
    let current_page = filter.page.unwrap_or(1).max(1);
    let offset = (current_page - 1) * page_size;

    // 2. 执行 COUNT 查询获取总数
    let mut count_builder = QueryBuilder::new("SELECT COUNT(*) FROM sub_stock_ratings");
    where_clauses_sub_stock_rating(&mut count_builder, &filter);

    let total: (i64,) = count_builder.build_query_as().fetch_one(pool).await?;
    let total_count = total.0;

    // 提前返回：如果总数为 0，直接返回空结果
    if total_count == 0 {
        return Ok(PaginatedResult::new(Vec::new(), 0, page_size, current_page));
    }

    // 3. 执行数据查询
    let mut data_builder = QueryBuilder::new(
        "SELECT
            stock_rating_key, rating_type, indicator_name, indicator_score,
            indicator_letter, sub_indicator_name, sub_indicator_value,
            sub_indicator_value_type, sub_indicator_score, sub_indicator_letter
         FROM sub_stock_ratings",
    );

    where_clauses_sub_stock_rating(&mut data_builder, &filter);

    // 业务排序：先按 rating_type 分类，再按主指标名称，最后按子指标名称排序
    // 这样前端展示时，同类指标会自然地聚合在一起
    data_builder
        .push(" ORDER BY rating_type ASC, indicator_name ASC, sub_indicator_name ASC LIMIT ")
        .push_bind(page_size)
        .push(" OFFSET ")
        .push_bind(offset);

    let items = data_builder
        .build_query_as::<SubStockRatingsRow>()
        .fetch_all(pool)
        .await?;

    // 4. 组装返回结果
    Ok(PaginatedResult::new(
        items,
        total_count,
        page_size,
        current_page,
    ))
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct LbAgentCfg {
    pub date: String,
    pub attribute: String,
    pub cfg: String,
}

pub async fn insert_cfg(
    pool: &Pool<Sqlite>,
    attribute: &str,
    cfg: &str,
) -> Result<i64, sqlx::Error> {
    let result = sqlx::query("INSERT INTO lb_agent_set_cfg (attribute, cfg) VALUES (?, ?)")
        .bind(attribute)
        .bind(cfg)
        .execute(pool)
        .await?;

    Ok(result.last_insert_rowid())
}

pub async fn upsert_by_attribute(
    pool: &Pool<Sqlite>,
    attribute: &str,
    new_cfg: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        INSERT INTO lb_agent_set_cfg (attribute, cfg) VALUES (?, ?)
        ON CONFLICT(attribute)
        DO UPDATE SET
            cfg = excluded.cfg,
            date = datetime('now', 'localtime')
        "#,
    )
        .bind(attribute)
        .bind(new_cfg)
        .execute(pool)
        .await?;

    Ok(())
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ChatMessageDbOut {
    pub id: i64,
    pub conversation_id: String,
    pub message_id: i64,
    pub message: String,
    pub role: String,
}

/// 数据库查询返回的完整消息结构
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")] // 💡 Tauri 最佳实践：自动将 snake_case 转为前端的 camelCase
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

pub async fn get_max_id_by_conversation_id(
    pool: &Pool<Sqlite>,
    conversation_id: &str,
) -> Result<i64, sqlx::Error> {
    let max_id: Option<i64> = Option::from(
        sqlx::query_scalar::<_, i64>(
            "SELECT MAX(message_id) FROM chat_messages WHERE conversation_id = ?",
        )
            .bind(conversation_id)
            .fetch_one(pool)
            .await?,
    );

    Ok(max_id.unwrap_or(0))
}

pub async fn insert_chat_message(
    pool: &Pool<Sqlite>,
    conversation_id: &str,
    message: &str,
    role: &str,
    system_prompt_id: i32,
) -> Result<ChatMessageDbOut, sqlx::Error> {
    // 1. 开启事务：保证 message_id 的单调递增和并发安全
    let mut tx = pool.begin().await?;

    // 2. 获取当前会话最大的 message_id
    // 注意：使用 fetch_optional 防止表为空时出错
    let max_id: Option<(i64,)> =
        sqlx::query_as("SELECT MAX(message_id) FROM chat_messages WHERE conversation_id = ?1")
            .bind(conversation_id)
            .fetch_optional(&mut *tx)
            .await?;

    // 如果没有任何消息，从 0 开始；否则在最大值基础上 +1
    let next_message_id = max_id.map_or(0, |row| row.0 + 1);

    // 3. 【避坑】在 Rust 端生成当前时间
    // 不要依赖 SQLite 的 DEFAULT CURRENT_TIMESTAMP，因为它生成的格式是 "YYYY-MM-DD HH:MM:SS"
    // 而 time crate 的 OffsetDateTime 默认期望 RFC3339 格式 ("YYYY-MM-DDTHH:MM:SSZ")
    // 在 Rust 端生成可以确保存入和读取的格式绝对一致，避免 RETURNING 映射时报错。
    let now = OffsetDateTime::now_utc();

    // 4. 执行插入并使用 RETURNING 返回完整数据
    let sql = r#"
        INSERT INTO chat_messages (
            conversation_id, message_id, message, role, prompt_id, created_at
        )
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)
         RETURNING
            id,
            conversation_id,
            message_id,
            message,
            role
    "#;

    let inserted_msg = sqlx::query_as::<_, ChatMessageDbOut>(sql)
        .bind(conversation_id)
        .bind(next_message_id)
        .bind(message)
        .bind(role)
        .bind(system_prompt_id)
        .bind(now)
        .fetch_one(&mut *tx)
        .await?;

    // 5. 提交事务
    tx.commit().await?;

    Ok(inserted_msg)
}

pub async fn get_cfg_by_attribute(
    pool: &Pool<Sqlite>,
    attribute: &str,
) -> Result<String, sqlx::Error> {
    // query_scalar 专门用于查询单列，直接返回 String
    let cfg: String = sqlx::query_scalar("SELECT cfg FROM lb_agent_set_cfg WHERE attribute = ?")
        .bind(attribute)
        .fetch_one(pool) // 找不到时会抛出 RowNotFound 错误
        .await?;

    Ok(cfg)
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

pub async fn insert_prompt(
    pool: &Pool<Sqlite>,
    name: &str,
    summary: &str,
    content: &str,
) -> Result<i64, sqlx::Error> {
    let result = sqlx::query("INSERT INTO prompts (name, summary, content) VALUES (?, ?, ?)")
        .bind(name)
        .bind(summary)
        .bind(content)
        .execute(pool)
        .await?;
    Ok(result.last_insert_rowid())
}

/// 根据 id 查找 prompt
pub async fn get_prompt_by_id(pool: &Pool<Sqlite>, id: i64) -> Result<PromptDBOut, sqlx::Error> {
    let prompt = sqlx::query_as::<_, PromptDBOut>(
        "SELECT id, name, summary, content FROM prompts WHERE id = ?",
    )
        .bind(id)
        .fetch_one(pool)
        .await?;

    Ok(prompt)
}

/// 根据 name 查找 prompt
pub async fn get_prompt_by_name(
    pool: &Pool<Sqlite>,
    name: &str,
) -> Result<PromptDBOut, sqlx::Error> {
    let prompt = sqlx::query_as::<_, PromptDBOut>(
        "SELECT id, name, summary, content FROM prompts WHERE name = ?",
    )
        .bind(name)
        .fetch_one(pool)
        .await?;

    Ok(prompt)
}

/// 全量获取所有 prompt 记录
pub async fn get_all_prompts(pool: &Pool<Sqlite>) -> Result<Vec<PromptDBOut>, sqlx::Error> {
    let prompts = sqlx::query_as::<_, PromptDBOut>(
        "SELECT id, name, summary, content FROM prompts ORDER BY id ASC",
    )
        .fetch_all(pool)
        .await?;

    Ok(prompts)
}

pub async fn update_prompt_by_id(
    pool: &SqlitePool,
    id: i64,
    name: &str,
    summary: &str,
    content: &str,
) -> Result<PromptDBOut, sqlx::Error> {
    // 使用 RETURNING 语法，在更新的同时直接返回更新后的行，避免了一次额外的 SELECT 查询
    let updated_prompt = sqlx::query_as::<_, PromptDBOut>(
        "UPDATE prompts
         SET name = ?, summary = ?, content = ?
         WHERE id = ?
         RETURNING id, name, summary, content"
    )
        .bind(name)
        .bind(summary)
        .bind(content)
        .bind(id)
        .fetch_one(pool)
        .await?;

    Ok(updated_prompt)
}

#[cfg(test)]
mod tests {
    use super::*; // 引用当前文件的代码
    use crate::db_init::initializer_sq::create_db;
    use crate::tool::common_tool::{
        option_quote2option_quote_row, parse_financial_json, stock_rating2sub_stock_ratings_row,
        valuation_data2valuation_sum_row, valuation_metric_data2sub_valuation_row,
    };
    use crate::tool::test_data::{
        BASETESTDATAAPPL, OPTION_TEST_DATA, RATINGSUMTESTDATA, VALUATION,
    };
    use longbridge::fundamental::ValuationData;
    use longbridge::quote::OptionQuote;
    use serde_json::from_str;

    #[test]
    fn test_add() {
        let test_data: Vec<OptionQuote> = from_str(OPTION_TEST_DATA).unwrap();
        println!("{:?}", test_data);
    }
    #[tokio::test]
    async fn test_add_option_quote_batch() {
        let test_data: Vec<OptionQuote> = from_str(OPTION_TEST_DATA).unwrap();
        let res = add_option_quote_batch(
            &option_quote2option_quote_row(&test_data),
            &create_db().await.unwrap(),
        )
            .await;
        match res {
            Ok(rows) => {
                println!("{}", rows);
            }
            Err(err) => {
                println!("{}", err);
            }
        }
    }
    #[tokio::test]
    async fn test_batch_insert_stock_sub_ratings() {
        let data: StockRatings = from_str(RATINGSUMTESTDATA).unwrap();
        let sub_ratings = stock_rating2sub_stock_ratings_row(data, "AAPL.US");
        let res = batch_insert_sub_stock_ratings(&create_db().await.unwrap(), sub_ratings).await;
        match res {
            Ok(rows) => {
                println!("{}", rows);
            }
            Err(err) => {
                println!("{}", err);
            }
        }
    }
    #[tokio::test]
    async fn test_batch_insert_stock_ratings() {
        let test_data: StockRatings = from_str(RATINGSUMTESTDATA).unwrap();
        let mut datas: Vec<StockRatings> = Vec::new();
        datas.push(test_data);
        let len = datas.len();
        let res =
            batch_insert_stock_ratings(&create_db().await.unwrap(), "AAPL.US".to_string(), datas)
                .await;
        match res {
            Ok(rows) => {
                println!("{}", rows);
                assert_eq!(rows, len as u64)
            }
            Err(err) => {
                println!("{}", err);
            }
        }
    }

    #[tokio::test]
    async fn test_insert_base_financial_data_batch() {
        let now = OffsetDateTime::now_utc();
        let millis = now.unix_timestamp();
        let test_data: Vec<BaseFinancialDataRow> =
            parse_financial_json(BASETESTDATAAPPL, "AAPL", millis).unwrap();
        let res = add_base_financial_data_batch(&test_data, &create_db().await.unwrap()).await;
        match res {
            Ok(rows) => {
                println!("rows {}", rows);
                assert_eq!(rows, test_data.len() as u64)
            }
            Err(err) => {
                println!("{}", err);
            }
        }
    }

    #[tokio::test]
    async fn test_batch_insert_stock_sum_valuations() {
        let raw_data: ValuationData = from_str(VALUATION).unwrap();

        let test_data = valuation_data2valuation_sum_row(&raw_data, "AAPL.US");
        let res = batch_insert_stock_sum_valuations(&create_db().await.unwrap(), &test_data).await;
        match res {
            Ok(rows) => {
                println!("rows {}", rows);
                assert_eq!(rows, test_data.len() as u64)
            }
            Err(err) => {
                println!("{}", err);
            }
        }
    }

    #[tokio::test]
    async fn test_batch_insert_stock_sub_valuations() {
        let raw_data: ValuationData = from_str(VALUATION).unwrap();

        let test_data = valuation_metric_data2sub_valuation_row(&raw_data, "AAPL.US");
        let res = batch_insert_stock_sub_valuations(&create_db().await.unwrap(), &test_data).await;
        match res {
            Ok(rows) => {
                println!("rows {}", rows);
                assert_eq!(rows, test_data.len() as u64)
            }
            Err(err) => {
                println!("{}", err);
            }
        }
    }

    #[tokio::test]
    async fn test_find_base_financial_data_by_symbol_year() {
        let res = find_base_financial_data_by_symbol_year(
            &create_db().await.unwrap(),
            "AAPL",
            2026,
            Some("Q2"),
            Some(FinancialReportKind::BalanceSheet),
        )
            .await;
        match res {
            Ok(rows) => {
                println!("total {}", rows.len())
            }
            Err(err) => {
                println!("{}", err);
            }
        }
    }

    /// 测试 1: 按 volume DESC 排序 (成交量降序)
    #[tokio::test]
    async fn test_sort_by_volume_desc() {
        let pool = &create_db().await.unwrap();

        // 第一页
        let filter1 = OptionQuoteFilter {
            sort_field: OptionQuoteSortField::Volume,
            sort_order: SortOrder::Desc,
            limit: Some(2),
            ..Default::default()
        };
        let res1 = query_option_quotes_paginated(&pool, filter1).await.unwrap();

        assert_eq!(res1.items.len(), 2);
        assert_eq!(res1.items[0].volume, 70); // id=1
        assert_eq!(res1.items[1].volume, 2); // id=3
        assert!(res1.has_next);

        // 第二页 (传入游标)
        let filter2 = OptionQuoteFilter {
            sort_field: OptionQuoteSortField::Volume,
            sort_order: SortOrder::Desc,
            cursor: res1.next_cursor,
            limit: Some(2),
            ..Default::default()
        };
        let res2 = query_option_quotes_paginated(&pool, filter2).await.unwrap();

        assert_eq!(res2.items.len(), 2);
        // 剩下的两条 volume 都是 0，此时按 id DESC 打破平局 (id=4 排在 id=2 前面)
        assert_eq!(res2.items[0].id.unwrap_or_default(), 4);
        assert_eq!(res2.items[1].id.unwrap_or_default(), 2);
        assert!(!res2.has_next);
    }

    /// 测试 2: 按 expiry_date ASC 排序 (到期日升序) + 结合业务条件
    #[tokio::test]
    async fn test_sort_by_date_asc_with_filter() {
        let pool = &create_db().await.unwrap();

        let filter = OptionQuoteFilter {
            direction: Some("C"), // 只看 Call
            sort_field: OptionQuoteSortField::ExpiryDate,
            sort_order: SortOrder::Asc,
            limit: Some(10),
            ..Default::default()
        };

        let res = query_option_quotes_paginated(&pool, filter).await.unwrap();
        assert_eq!(res.items.len(), 2);
        assert_eq!(res.items[0].id.unwrap_or_default(), 1); // id 小的在前 (打破平局)
        assert_eq!(res.items[1].id.unwrap_or_default(), 3);
        assert!(!res.has_next);
    }

    /// 测试 3: 默认按 ID DESC 排序 (最新数据在前)
    #[tokio::test]
    async fn test_default_sort_id_desc() {
        let pool = &create_db().await.unwrap();
        let filter = OptionQuoteFilter {
            limit: Some(2),
            ..Default::default() // 默认 ID DESC
        };

        let res = query_option_quotes_paginated(&pool, filter).await.unwrap();
        assert_eq!(res.items[0].id.unwrap_or_default(), 4);
        assert_eq!(res.items[1].id.unwrap_or_default(), 3);
        assert!(res.has_next);
    }

    /// 测试 2: symbol + report_period (精确查询某一季度)
    #[tokio::test]
    async fn test_query_by_symbol_and_period() {
        let pool = &create_db().await.unwrap();
        let filter = StockRatingsFilter {
            symbol: "AAPL.US",
            report_period: Some(2026),
            report_period_str: None,
            page: None,
            page_size: None,
        };

        let res = query_stock_ratings_paginated(&pool, filter).await.unwrap();

        assert_eq!(res.total, 1);
        assert_eq!(res.items[0].multi_score, "0.58");
        assert_eq!(res.items[0].report_period_str, "Q1");
    }

    // query_base_financial_data_paginated test-------------------------------------------------------------------

    /// 测试 1: 仅传必选条件 symbol (查询 AAPL 所有财务数据)
    #[tokio::test]
    async fn test_query_by_symbol_only() {
        let pool = &create_db().await.unwrap();
        let filter = BaseFinancialDataFilter {
            symbol: "AAPL",
            fp_end: None,
            kind: None,
            indicator: None,
            page: None,
            page_size: None,
        };

        let res = query_base_financial_data_paginated(&pool, filter)
            .await
            .unwrap();

        assert_eq!(res.total, 1134);
        assert_eq!(res.items.len(), 20);
    }

    /// 测试 2: symbol + kind (查询资产负债表 bs)
    #[tokio::test]
    async fn test_query_by_symbol_and_kind() {
        let pool = &create_db().await.unwrap();
        let filter = BaseFinancialDataFilter {
            symbol: "AAPL",
            fp_end: None,
            kind: Some("BS"), // 只看资产负债表
            indicator: None,
            page: None,
            page_size: None,
        };

        let res = query_base_financial_data_paginated(&pool, filter)
            .await
            .unwrap();

        assert_eq!(res.total, 462);
        assert_eq!(res.items[0].indicator, "TotalAssets");
    }

    /// 测试 3: symbol + indicator + save_time (精确查询某次快照的特定指标)
    #[tokio::test]
    async fn test_query_multiple_conditions() {
        let pool = &create_db().await.unwrap();
        let filter = BaseFinancialDataFilter {
            symbol: "AAPL",
            fp_end: Some(1751083200),
            kind: Some("IS"),
            indicator: Some("EPS"),
            page: None,
            page_size: None,
        };

        let res = query_base_financial_data_paginated(&pool, filter)
            .await
            .unwrap();

        assert_eq!(res.total, 1);
        assert_eq!(res.items[0].value, Some("1.5700".to_string()));
        assert_eq!(res.items[0].period, "Q3 2025");
    }

    /// 测试 4: 分页逻辑测试
    #[tokio::test]
    async fn test_pagination_logic() {
        let pool = &create_db().await.unwrap();

        // 第 1 页，每页 2 条
        let filter_p1 = BaseFinancialDataFilter {
            symbol: "AAPL",
            fp_end: None,
            kind: None,
            indicator: None,
            page: Some(1),
            page_size: Some(2),
        };
        let res_p1 = query_base_financial_data_paginated(&pool, filter_p1)
            .await
            .unwrap();

        assert_eq!(res_p1.items.len(), 2);
        assert_eq!(res_p1.total, 1134);
        assert_eq!(res_p1.total_pages, 567);
        assert!(res_p1.has_next);

        // 第 2 页
        let filter_p2 = BaseFinancialDataFilter {
            symbol: "AAPL",
            fp_end: None,
            kind: None,
            indicator: None,
            page: Some(2),
            page_size: Some(2),
        };
        let res_p2 = query_base_financial_data_paginated(&pool, filter_p2)
            .await
            .unwrap();

        assert_eq!(res_p2.items.len(), 2);
        assert!(res_p2.has_next);

        // 确保两页数据不重复
        assert_eq!(res_p1.items[0].indicator, res_p2.items[0].indicator);
    }

    /// 测试 5: 查询不存在的股票
    #[tokio::test]
    async fn test_query_non_existent_symbol() {
        let pool = &create_db().await.unwrap();
        let filter = BaseFinancialDataFilter {
            symbol: "TSLpoA",
            fp_end: None,
            kind: None,
            indicator: None,
            page: None,
            page_size: None,
        };

        let res = query_base_financial_data_paginated(&pool, filter)
            .await
            .unwrap();

        assert_eq!(res.total, 0);
        assert_eq!(res.items.len(), 0);
        assert_eq!(res.total_pages, 0);
    }

    //     query_sub_stock_ratings_paginated test -------------------------------------------------
    /// 测试 1: 仅传必传条件 (查询 AAPL 2024 Q1 的所有子指标)
    #[tokio::test]
    async fn test_query_by_key_only() {
        let pool = &create_db().await.unwrap();
        let filter = SubStockRatingsFilter {
            stock_rating_key: "AAPL.US_2026_Q1",
            rating_type: None,
            indicator_name: None,
            page: None,
            page_size: None,
        };

        let res = query_sub_stock_ratings_paginated(&pool, filter)
            .await
            .unwrap();

        assert_eq!(res.total, 34);
        assert_eq!(res.items.len(), 20);
        assert_eq!(res.items[0].rating_type, 1);
        assert_eq!(res.items[0].indicator_name, "Growth Score");
    }

    /// 测试 2: key + rating_type (只查询 AAPL 的盈利能力子指标)
    #[tokio::test]
    async fn test_query_by_key_and_type() {
        let pool = &create_db().await.unwrap();
        let filter = SubStockRatingsFilter {
            stock_rating_key: "AAPL.US_2026_Q1",
            rating_type: Some(1), // 1 = Profitability
            indicator_name: None,
            page: None,
            page_size: None,
        };

        let res = query_sub_stock_ratings_paginated(&pool, filter)
            .await
            .unwrap();

        assert_eq!(res.total, 8);
        assert!(res.items.iter().all(|r| r.rating_type == 1));
    }

    /// 测试 3: key + indicator_name (精确查询特定主指标下的子指标)
    #[tokio::test]
    async fn test_query_by_key_and_indicator_name() {
        let pool = &create_db().await.unwrap();
        let filter = SubStockRatingsFilter {
            stock_rating_key: "AAPL.US_2026_Q1",
            rating_type: None,
            indicator_name: Some("Growth Score"),
            page: None,
            page_size: None,
        };

        let res = query_sub_stock_ratings_paginated(&pool, filter)
            .await
            .unwrap();

        assert_eq!(res.total, 12);
        assert_eq!(res.items[0].sub_indicator_name, "Net Profit YoY");
        assert_eq!(res.items[1].sub_indicator_name, "Net Profit YoY");
    }

    /// 测试 4: 分页测试
    #[tokio::test]
    async fn test_pagination() {
        let pool = &create_db().await.unwrap();

        // 第 1 页，每页 2 条
        let filter = SubStockRatingsFilter {
            stock_rating_key: "AAPL.US_2026_Q1",
            rating_type: None,
            indicator_name: None,
            page: Some(1),
            page_size: Some(2),
        };
        let res = query_sub_stock_ratings_paginated(&pool, filter)
            .await
            .unwrap();

        assert_eq!(res.items.len(), 2);
        assert_eq!(res.total, 34);
        assert_eq!(res.total_pages, 17);
        assert!(res.has_next);
    }

    #[tokio::test]
    async fn test_insert_prompt_success() {
        let pool = &create_db().await.unwrap();

        let name = "test_prompt";
        let summary = "This is a test summary";
        let content = "This is the test content";

        // 1. 测试首次插入，验证返回的 ID 为 1
        let id = insert_prompt(&pool, name, summary, content)
            .await
            .expect("Insert should succeed");

        // 2. 从数据库查询，验证数据是否真正落库且内容一致
        let row: (String, String, String) =
            sqlx::query_as("SELECT name, summary, content FROM prompts WHERE id = ?")
                .bind(id)
                .fetch_one(pool)
                .await
                .expect("Failed to fetch inserted row");

        assert_eq!(row.0, name);
        assert_eq!(row.1, summary);
        assert_eq!(row.2, content);
    }
}
