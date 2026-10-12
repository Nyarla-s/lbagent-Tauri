use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use time::{Date, OffsetDateTime};

#[derive(Debug, Deserialize)]
pub(crate) struct RegisterResponse {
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

// ---- 中间结构体 ----
#[derive(Deserialize)]
pub(crate) struct Root {
    #[serde(rename = "IS")]
    pub is: Option<Category>,
    #[serde(rename = "CF")]
    pub cf: Option<Category>,
    #[serde(rename = "BS")]
    pub bs: Option<Category>,
}
#[derive(Deserialize)]
pub(crate) struct Category {
    #[serde(default)]
    pub indicators: Vec<Indicator>,
    #[serde(default)]
    pub currency: Option<String>,
}
#[derive(Deserialize)]
pub(crate) struct Indicator {
    #[serde(default)]
    pub accounts: Vec<Account>,
    #[serde(default)]
    pub currency: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
}
#[derive(Deserialize)]
pub(crate) struct Account {
    #[serde(default)]
    pub field: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub industry_ranking: Option<String>,
    #[serde(default)]
    pub values: Vec<ValueEntry>,
}
#[derive(Deserialize)]
pub(crate) struct ValueEntry {
    #[serde(default)]
    pub fp_end: Option<String>,
    #[serde(default)]
    pub period: Option<String>,
    #[serde(default)]
    pub year: Option<i32>,
    #[serde(default)]
    pub value: Option<String>,
    #[serde(default)]
    pub ratio: Option<String>,
    #[serde(default)]
    pub yoy: Option<String>,
    #[serde(default)]
    pub percent: Option<bool>,
}

/// sqlx raw data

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

pub struct SubValuationSumRow {
    pub symbol: String,
    // pe、pb、ps、dvd_yld
    pub kind: String,

    pub timestamp: OffsetDateTime,

    pub value: Option<Decimal>,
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
