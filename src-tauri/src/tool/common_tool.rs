use crate::repo::sqlite_repo::{
    BaseFinancialDataRow, OptionQuoteRow, SubStockRatingsRow, SubValuationSumRow, ValuationSumRow,
};
use longbridge::fundamental::{FinancialReportKind, StockRatings, ValuationData};
use longbridge::quote::{OptionDirection, OptionQuote, OptionType};
use regex::Regex;
use rust_decimal::Decimal;
use serde::Deserialize;
use serde_json::Value;
use std::str::FromStr;
use time::OffsetDateTime;

// ---- 中间结构体 ----
#[derive(Deserialize)]
struct Root {
    #[serde(rename = "IS")]
    is: Option<Category>,
    #[serde(rename = "CF")]
    cf: Option<Category>,
    #[serde(rename = "BS")]
    bs: Option<Category>,
}
#[derive(Deserialize)]
struct Category {
    #[serde(default)]
    indicators: Vec<Indicator>,
    #[serde(default)]
    currency: Option<String>,
}
#[derive(Deserialize)]
struct Indicator {
    #[serde(default)]
    accounts: Vec<Account>,
    #[serde(default)]
    currency: Option<String>,
    #[serde(default)]
    title: Option<String>,
}
#[derive(Deserialize)]
struct Account {
    #[serde(default)]
    field: Option<String>,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    industry_ranking: Option<String>,
    #[serde(default)]
    values: Vec<ValueEntry>,
}
#[derive(Deserialize)]
struct ValueEntry {
    #[serde(default)]
    fp_end: Option<String>,
    #[serde(default)]
    period: Option<String>,
    #[serde(default)]
    year: Option<i32>,
    #[serde(default)]
    value: Option<String>,
    #[serde(default)]
    ratio: Option<String>,
    #[serde(default)]
    yoy: Option<String>,
    #[serde(default)]
    percent: Option<bool>,
}

// ---- 工具函数 ----
fn parse_decimal_opt(s: &Option<String>) -> Option<Decimal> {
    match s {
        Some(st) if !st.trim().is_empty() => Decimal::from_str(&st.trim()).ok(),
        _ => None,
    }
}

// ---- 主函数 ----
pub fn parse_financial_json(
    json: &str,
    symbol: &str,
    save_time: i64,
) -> Result<Vec<BaseFinancialDataRow>, serde_json::Error> {
    let root: Root = match serde_json::from_str(json) {
        Ok(val) => val,
        Err(e) => {
            println!("JSON prase err: {}", e);
            return Err(e);
        }
    };

    fn collect_from_category(
        cat_opt: &Option<Category>,
        kind: FinancialReportKind,
        symbol: &str,
        save_time: i64,
    ) -> Vec<BaseFinancialDataRow> {
        let mut out = Vec::new();
        if let Some(cat) = cat_opt {
            for ind in &cat.indicators {
                for acc in &ind.accounts {
                    let indicator_field =
                        acc.field.clone().or(acc.name.clone()).unwrap_or_default();
                    let industry_ranking = acc.industry_ranking.clone();
                    let currency = ind.currency.clone().or(cat.currency.clone());
                    for v in &acc.values {
                        let period = v.period.clone().unwrap_or_default();
                        let quarter_str = Some(
                            r_extract_fiscal_info(&*period)
                                .unwrap_or_default()
                                .quarter_str,
                        );
                        out.push(BaseFinancialDataRow {
                            symbol: symbol.to_string(),
                            save_time,
                            kind: String::from(kind_to_str(&kind)),
                            indicator: indicator_field.clone(),
                            industry_ranking: industry_ranking.clone(),
                            currency: currency.clone(),
                            period: period.clone(),
                            year: v.year,
                            quarter_str,
                            fp_end: v.fp_end.clone(),
                            value: v.value.clone(),
                            ratio: v.ratio.clone(),
                            percent: v.percent.unwrap_or(false),
                            yoy: v.yoy.clone(),
                        });
                    }
                }
            }
        }
        out
    }

    let mut res = Vec::new();
    res.extend(collect_from_category(
        &root.bs,
        FinancialReportKind::BalanceSheet,
        &symbol,
        save_time,
    ));
    res.extend(collect_from_category(
        &root.cf,
        FinancialReportKind::CashFlow,
        &symbol,
        save_time,
    ));
    res.extend(collect_from_category(
        &root.is,
        FinancialReportKind::IncomeStatement,
        &symbol,
        save_time,
    ));
    Ok(res)
}

#[derive(Debug, PartialEq)]
pub struct FiscalInfo {
    pub year: i32,           // 数字：如 2026
    pub quarter_str: String, // 字符串：如 "Q1", "-Q1", "_Q1" 等
}

impl Default for FiscalInfo {
    fn default() -> Self {
        Self {
            year: OffsetDateTime::now_utc().year(),
            quarter_str: "".to_string(),
        }
    }
}

/// 从字符串中提取年份和季度。 类似2027 Q2
/// 逻辑：匹配4位数字，然后抓取紧随其后的非空白字符作为“季度”部分。
pub fn extract_fiscal_info(input: &str) -> Option<FiscalInfo> {
    // 正则解释：
    // (\d{4})          - 第一个捕获组：匹配 4 位数字（年份）
    // [ \t]*           - 匹配可选的空格或制表符（处理 "2026 Q1" 或 "2026Q1"）
    // ([^\s]+)         - 第二个捕获组：匹配接下来的一串非空白字符（这就是季度部分）
    let re = Regex::new(r"(\d{4})[ \t]*([^\s]+)").unwrap();

    if let Some(caps) = re.captures(input) {
        // 提取并转换年份为 i32
        let year_str = caps.get(1)?.as_str();
        let year = year_str.parse::<i32>().ok()?;

        // 获取季度部分作为字符串（例如 "Q1", "-Q1", 或直接的数字）
        let quarter_str = caps.get(2)?.as_str().to_string();

        Some(FiscalInfo { year, quarter_str })
    } else {
        None
    }
}

/// 从字符串中提取年份和季度。 类似q2 2027
/// 逻辑：匹配4位数字，然后抓取紧随其后的非空白字符作为“季度”部分。
pub fn r_extract_fiscal_info(input: &str) -> Option<FiscalInfo> {
    // 正则解释：
    // (\d{4})          - 第一个捕获组：匹配 4 位数字（年份）
    // [ \t]*           - 匹配可选的空格或制表符（处理 "2026 Q1" 或 "2026Q1"）
    // (\S+)         - 第二个捕获组：匹配接下来的一串非空白字符（这就是季度部分）
    let re = Regex::new(r"(\S+)[ \t]*(\d{4})").unwrap();

    if let Some(caps) = re.captures(input) {
        // 提取并转换年份为 i32
        let year_str = caps.get(2)?.as_str();
        let year = year_str.parse::<i32>().ok()?;

        // 获取季度部分作为字符串（例如 "Q1", "-Q1", 或直接的数字）
        let quarter_str = caps.get(1)?.as_str().to_string();

        Some(FiscalInfo { year, quarter_str })
    } else {
        None
    }
}

pub fn to_string_from_json(value: &Value) -> String {
    match value {
        Value::Number(n) => n.to_string(),
        Value::String(s) => (*s).clone(),
        Value::Null => "".to_string(),
        _ => format!("{:?}", value),
    }
}

pub fn stock_rating2sub_stock_ratings_row(
    ratings: StockRatings,
    symbol: &str,
) -> Vec<SubStockRatingsRow> {
    let mut rows: Vec<SubStockRatingsRow> = Vec::new();
    let fic: FiscalInfo = extract_fiscal_info(&ratings.report_period_txt).unwrap_or_default();
    for category in ratings.ratings {
        let rating_type = category.kind;
        for indicator in category.sub_indicators {
            let indicator_name = indicator.indicator.name;
            let indicator_score = to_string_from_json(&indicator.indicator.score);
            let indicator_letter = indicator.indicator.letter;

            for sub_indicator in indicator.sub_indicators {
                let tmp_indicator_name = indicator_name.clone();
                let tmp_indicator_score = indicator_score.clone();
                let tmp_indicator_letter = indicator_letter.clone();
                let sub_row: SubStockRatingsRow = SubStockRatingsRow {
                    stock_rating_key: format!("{}_{}_{}", symbol, fic.year, fic.quarter_str),
                    rating_type,
                    indicator_name: tmp_indicator_name,
                    indicator_score: tmp_indicator_score,
                    indicator_letter: tmp_indicator_letter,
                    sub_indicator_name: sub_indicator.name,
                    sub_indicator_value: sub_indicator.value,
                    sub_indicator_value_type: sub_indicator.value_type,
                    sub_indicator_score: to_string_from_json(&sub_indicator.score),
                    sub_indicator_letter: sub_indicator.letter,
                };
                rows.push(sub_row);
            }
        }
    }

    rows
}

pub fn valuation_data2valuation_sum_row(
    data: &ValuationData,
    symbol: &str,
) -> Vec<ValuationSumRow> {
    let mut res = Vec::<ValuationSumRow>::new();
    let raw_data = &data.metrics;
    let time = OffsetDateTime::now_utc();
    if raw_data.ps.is_some() {
        let ps = raw_data.ps.as_ref().unwrap();
        res.push(ValuationSumRow {
            symbol: String::from(symbol),
            kind: "ps".to_string(),
            timestamp: time,
            high_value: ps.high,
            middle_value: ps.median,
            low_value: ps.low,
            desc: ps.desc.clone(),
        })
    }
    if raw_data.pe.is_some() {
        let pe = raw_data.pe.as_ref().unwrap();
        res.push(ValuationSumRow {
            symbol: String::from(symbol),
            kind: "pe".to_string(),
            timestamp: time,
            high_value: pe.high,
            middle_value: pe.median,
            low_value: pe.low,
            desc: pe.desc.clone(),
        })
    }

    if raw_data.pb.is_some() {
        let pb = raw_data.pb.as_ref().unwrap();
        res.push(ValuationSumRow {
            symbol: String::from(symbol),
            kind: "pb".to_string(),
            timestamp: time,
            high_value: pb.high,
            middle_value: pb.median,
            low_value: pb.low,
            desc: pb.desc.clone(),
        })
    }

    if raw_data.dvd_yld.is_some() {
        let dvd_yld = raw_data.dvd_yld.as_ref().unwrap();
        res.push(ValuationSumRow {
            symbol: String::from(symbol),
            kind: "dvd_yld".to_string(),
            timestamp: time,
            high_value: dvd_yld.high,
            middle_value: dvd_yld.median,
            low_value: dvd_yld.low,
            desc: dvd_yld.desc.clone(),
        })
    }
    res
}

pub fn valuation_metric_data2sub_valuation_row(
    data: &ValuationData,
    symbol: &str,
) -> Vec<SubValuationSumRow> {
    let mut res = Vec::<SubValuationSumRow>::new();

    let raw_data = &data.metrics;

    if raw_data.pe.is_some() {
        let pe = raw_data.pe.as_ref().unwrap();
        for sub in &pe.list {
            res.push({
                SubValuationSumRow {
                    symbol: String::from(symbol),
                    kind: "pe".to_string(),
                    timestamp: sub.timestamp,
                    value: sub.value.clone(),
                }
            });
        }
    }

    if raw_data.pb.is_some() {
        let pb = raw_data.pb.as_ref().unwrap();
        for sub in &pb.list {
            res.push({
                SubValuationSumRow {
                    symbol: String::from(symbol),
                    kind: "pb".to_string(),
                    timestamp: sub.timestamp,
                    value: sub.value,
                }
            });
        }
    }

    if raw_data.ps.is_some() {
        let ps = raw_data.ps.as_ref().unwrap();
        for sub in &ps.list {
            res.push({
                SubValuationSumRow {
                    symbol: String::from(symbol),
                    kind: "ps".to_string(),
                    timestamp: sub.timestamp,
                    value: sub.value,
                }
            });
        }
    }

    if raw_data.dvd_yld.is_some() {
        let dvd_yld = raw_data.dvd_yld.as_ref().unwrap();
        for sub in &dvd_yld.list {
            res.push({
                SubValuationSumRow {
                    symbol: String::from(symbol),
                    kind: "dvd_yld".to_string(),
                    timestamp: sub.timestamp,
                    value: sub.value,
                }
            });
        }
    }

    res
}

pub fn option_type_to_str(t: &OptionType) -> &'static str {
    match t {
        OptionType::Unknown => "Unknown",
        OptionType::American => "A",
        OptionType::Europe => "U",
    }
}

pub fn option_direction_to_str(d: &OptionDirection) -> &'static str {
    match d {
        OptionDirection::Unknown => "Unknown",
        OptionDirection::Put => "P",
        OptionDirection::Call => "C",
    }
}

pub fn kind_to_str(kind: &FinancialReportKind) -> &'static str {
    match kind {
        FinancialReportKind::IncomeStatement => "IS",
        FinancialReportKind::BalanceSheet => "BS",
        FinancialReportKind::CashFlow => "CF",
        FinancialReportKind::All => "ALL",
    }
}

/// 处理 null 或 不同类型到字符串的转换
pub fn json_value2string(val: Value) -> String {
    match val {
        Value::Null => "".to_string(), // 如果是空，存入空字符串或按需处理
        Value::Number(n) => n.to_string(),
        Value::String(s) => s,
        _ => format!("{:?}", val), // 其他情况（如数组）转为描述性字符串
    }
}

pub fn option_quote2option_quote_row(raw_quote: &Vec<OptionQuote>) -> Vec<OptionQuoteRow> {
    let mut res = Vec::<OptionQuoteRow>::new();
    for quote in raw_quote {
        let tmp = OptionQuoteRow {
            id: None,
            symbol: quote.symbol.clone(),
            last_done: quote.last_done.to_string(),
            prev_close: quote.prev_close.to_string(),
            open: quote.open.to_string(),
            high: quote.high.to_string(),
            low: quote.low.to_string(),
            timestamp: quote.timestamp,
            volume: quote.volume,
            turnover: quote.turnover.to_string(),
            trade_status: String::from(quote.trade_status.as_str_name()),
            implied_volatility: quote.implied_volatility.to_string(),
            open_interest: quote.open_interest,
            expiry_date: quote.expiry_date,
            strike_price: quote.strike_price.to_string(),
            contract_multiplier: quote.contract_multiplier.to_string(),
            contract_type: String::from(option_type_to_str(&quote.contract_type)),
            contract_size: quote.contract_size.to_string(),
            direction: String::from(option_direction_to_str(&quote.direction)),
            historical_volatility: quote.historical_volatility.to_string(),
            underlying_symbol: quote.underlying_symbol.clone(),
        };
        res.push(tmp)
    }

    res
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tool::common_tool::parse_financial_json;
    use crate::tool::test_data::BASETESTDATAAPPL;

    #[test]
    fn parse_financial_json_test() {
        let res = parse_financial_json(BASETESTDATAAPPL, "aapl", 99);

        match res {
            Ok(o) => {
                println!("len {}", o.len())
            }
            Err(_) => {}
        }
    }

    #[test]
    fn test_extract_fiscal_info() {
        assert_eq!(extract_fiscal_info("2026 Q1").unwrap().year, 2026);
        assert_eq!(extract_fiscal_info("2026 Q1").unwrap().quarter_str, "Q1");

        assert_eq!(extract_fiscal_info("2026-Q1").unwrap().year, 2026);
        assert_eq!(extract_fiscal_info("2026-Q1").unwrap().quarter_str, "-Q1");

        assert_eq!(extract_fiscal_info("2026_Q1").unwrap().year, 2026);
        assert_eq!(extract_fiscal_info("2026_Q1").unwrap().quarter_str, "_Q1");

        assert_eq!(extract_fiscal_info("2025.Q3").unwrap().year, 2025);
        assert_eq!(extract_fiscal_info("2025.Q3").unwrap().quarter_str, ".Q3");
    }

    #[test]
    fn test_r_extract_fiscal_info() {
        assert_eq!(r_extract_fiscal_info("Fy 2026").unwrap().year, 2026);
        assert_eq!(r_extract_fiscal_info("Fy 2026").unwrap().quarter_str, "Fy");

        assert_eq!(r_extract_fiscal_info("q1-2026").unwrap().year, 2026);
        assert_eq!(r_extract_fiscal_info("q1-2026").unwrap().quarter_str, "q1-");

        assert_eq!(r_extract_fiscal_info("Q1_2026").unwrap().year, 2026);
        assert_eq!(r_extract_fiscal_info("Q1_2026").unwrap().quarter_str, "Q1_");

        assert_eq!(r_extract_fiscal_info("Q3.2025").unwrap().year, 2025);
        assert_eq!(r_extract_fiscal_info("Q3.2025").unwrap().quarter_str, "Q3.");

        assert_eq!(r_extract_fiscal_info("Q3 2025").unwrap().year, 2025);
        assert_eq!(r_extract_fiscal_info("Q3 2025").unwrap().quarter_str, "Q3");
    }
}
