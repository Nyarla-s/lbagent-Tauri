static SQLITE_OPTION_QUOTE_REALTIME: &'static str = r#"CREATE TABLE IF NOT EXISTS option_quote (
    -- 证券代码 + 到期日 + 行权价 + 方向 一般可以唯一确定一条期权合约
    id                  INTEGER PRIMARY KEY AUTOINCREMENT,
    symbol              TEXT    NOT NULL,          -- Security code
    last_done           TEXT    NOT NULL,          -- Decimal
    prev_close          TEXT    NOT NULL,          -- Decimal
    open                TEXT    NOT NULL,          -- Decimal
    high                TEXT    NOT NULL,          -- Decimal
    low                 TEXT    NOT NULL,          -- Decimal
    timestamp           TEXT    NOT NULL,          -- RFC3339 时间字符串
    volume              INTEGER NOT NULL,          -- i64
    turnover            TEXT    NOT NULL,          -- Decimal
    trade_status        TEXT    NOT NULL,          -- TradeStatus 枚举，按字符串保存
    implied_volatility  TEXT    NOT NULL,          -- Decimal
    open_interest       INTEGER NOT NULL,          -- i64
    expiry_date         TEXT    NOT NULL,          -- Date，建议 YYYY-MM-DD
    strike_price        TEXT    NOT NULL,          -- Decimal
    contract_multiplier TEXT    NOT NULL,          -- Decimal
    contract_type       TEXT    NOT NULL,          -- OptionType 枚举
    contract_size       TEXT    NOT NULL,          -- Decimal
    direction           TEXT    NOT NULL,          -- OptionDirection 枚举
    historical_volatility TEXT  NOT NULL,          -- Decimal
    underlying_symbol   TEXT    NOT NULL,          -- String

    -- 更新时间（插入/更新时自行写入，建议用 RFC3339 文本或 Unix 时间戳）
    update_time         TEXT    NOT NULL
);
"#;
static SQLITE_OPTION_QUOTE_REALTIME_NAME: &'static str = "option_quote_realtime Table";
static OPT_SYMBOL: &str = r#"
CREATE TABLE IF NOT EXISTS option_detail_status (
    symbol_opt TEXT    NOT NULL,        -- 期权代码
    has_detail INTEGER NOT NULL,        -- 布尔：0 = false, 1 = true
    PRIMARY KEY (symbol_opt)
);
"#;

static OPT_SYMBOL_NAME: &str = "option_detail_status Table";

static BASE_FINANCIAL_DATA: &str = r#"
CREATE TABLE IF NOT EXISTS  base_financial_data (
                                     id INTEGER PRIMARY KEY AUTOINCREMENT,
                                     symbol TEXT NOT NULL,           -- 标的代码
                                     save_time INTEGER NOT NULL,     -- 保存时间（Unix 时间戳）
                                     kind TEXT NOT NULL,             -- 类别: bs, cf, is 等
                                     indicator TEXT NOT NULL,        -- 指标
                                     industry_ranking TEXT,          -- 行业排名
                                     currency TEXT,                  -- 货币
                                     period TEXT NOT NULL,           -- 报告期标签
                                     year INTEGER,                   -- 财政年度
                                     quarter_str TEXT,               -- 财政季度
                                     fp_end TEXT,                    -- 报告期结束时间戳
                                     value TEXT,                     -- 报告值，Decimal 用字符串存储
                                     ratio TEXT,                     -- 比率值，Decimal 用字符串存储
                                     percent BOOLEAN NOT NULL,       -- 比率值是否为百分比
                                     yoy TEXT                        -- 同比增长率，Decimal 用字符串存储
);
"#;

static BASE_FINANCIAL_DATA_NAME: &str = "base_financial_data Table";

static RATING_SUM_DATA: &str = r#"

CREATE TABLE IF NOT EXISTS stock_ratings (
    -- symbol: TEXT NOT NULL (String 在 Rust 中对应数据库的 TEXT)
                                             symbol TEXT NOT NULL,

    -- report_period: INTEGER (Rust 的 i32 或 i64 在 SQLite 中对应 INTEGER)
                                             report_period INTEGER NOT NULL,

    -- report_period_str: 被提取出的 "Q1" 等字符串，存为 TEXT
                                             report_period_str TEXT,

    -- 以下字段由于在 Rust 中是 String 且有 serde(default)，映射为 TEXT
    -- 如果这些数据可能为空，在 SQL 中可以去掉 NOT NULL（默认就是可空的）
                                             scale_txt_name TEXT,
                                             report_period_txt TEXT,
                                             multi_score TEXT,
                                             multi_letter TEXT,
                                             multi_score_change INTEGER, -- i32 对应 INTEGER
                                             industry_name TEXT,
                                             industry_rank TEXT,
                                             industry_total TEXT,
                                             industry_mean_score TEXT,
                                             industry_median_score TEXT,

    -- 定义复合主键：确保同一个符号在同一个报告周期内只有一条记录
                                             PRIMARY KEY (symbol, report_period,report_period_str)
);

"#;

static RATING_SUM_DATA_NAME: &str = "stock_ratings Table";

static SUB_RATING_DATA: &str = r#"

CREATE TABLE IF NOT EXISTS sub_stock_ratings (
    -- stock_rating_key: 被定义为 symbol_reportperiod_reportperiodstr 拼接而成
    -- 因为它包含了核心标识信息，设为 TEXT NOT NULL
                                                 stock_rating_key TEXT NOT NULL,

    -- rating_type: Rust 中的 i32 对应 SQLite 的 INTEGER
                                                 rating_type INTEGER,

    -- indicator_name: 名称相关字段用 TEXT
                                                 indicator_name TEXT,

    -- indicator_score: 在 Rust 中是 String (处理了 null/float/int)，存为 TEXT
                                                 indicator_score TEXT,

    -- indicator_letter: 字母等级，存为 TEXT
                                                 indicator_letter TEXT,

    -- sub_indicator_name: 子指标名称，存为 TEXT
                                                 sub_indicator_name TEXT,

    -- sub_indicator_value: 原始数值或描述，存为 TEXT
                                                 sub_indicator_value TEXT,

    -- sub_indicator_value_type: 如 "percent"，存为 TEXT
                                                 sub_indicator_value_type TEXT,

    -- sub_indicator_score: 子指标得分，存为 TEXT
                                                 sub_indicator_score TEXT,

    -- sub_indicator_letter: 子项字母等级，存为 TEXT
                                                 sub_indicator_letter TEXT
);

"#;

static SUB_RATING_DATA_NAME: &str = "sub_stock_ratings Table";

static VALUATION_SUM: &str = r#"

CREATE TABLE IF NOT EXISTS valuation_sum (
                                   symbol TEXT NOT NULL,
                                   kind TEXT NOT NULL,
                                   timestamp TEXT NOT NULL,
                                   high_value TEXT,
                                   middle_value TEXT,
                                   low_value TEXT,
                                   desc TEXT NOT NULL,
                                   PRIMARY KEY (symbol, kind, timestamp)
);

"#;

static VALUATION_SUM_NAME: &str = "valuation_sum_row Table";

static SUB_VALUATION: &str = r#"

CREATE TABLE IF NOT EXISTS sub_valuation (
                                       symbol TEXT NOT NULL,
                                       kind TEXT NOT NULL,
                                       timestamp TEXT NOT NULL,
                                       value TEXT,
                                       PRIMARY KEY (symbol, kind, timestamp)
);

"#;

static SUB_VALUATION_NAME: &str = "valuation_sum_row Table";

static LB_AGENT_SET_CFG_NAME: &str = "lb_agent_set_cfg table";

static LB_AGENT_SET_CFG: &str = r#"

CREATE TABLE IF NOT EXISTS lb_agent_set_cfg (
    attribute TEXT NOT NULL UNIQUE,
    cfg TEXT NOT NULL,
    date TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
);

"#;
static CHAT_MESSAGE_TABLE_NAME: &str = "chat_messages";
static CHAT_MESSAGE_TABLE: &str = r#"

CREATE TABLE IF NOT EXISTS chat_messages (
    -- 全局物理主键 (自增)，保证每一行在数据库层面的绝对唯一
    id INTEGER PRIMARY KEY AUTOINCREMENT,

    -- 会话 ID
    conversation_id TEXT NOT NULL,

    -- 局部消息 ID (在同一个会话下唯一且单调递增，建议使用 INTEGER)
    message_id INTEGER NOT NULL,

    -- 消息具体内容
    message TEXT NOT NULL,

    -- 角色
    role TEXT NOT NULL CHECK (role IN ('system', 'user', 'assistant', 'tool')),

    -- 是否隔离
    isolated INTEGER NOT NULL DEFAULT 0,

    -- 系统提示词 ID
    prompt_id INTEGER,

    -- 创建时间
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,

    -- 软删除时间
    deleted_at DATETIME DEFAULT NULL,

    -- [核心优化] 联合唯一约束：保证同一会话下 message_id 绝对不重复
    -- SQLite 会自动为 UNIQUE 约束创建一个底层唯一索引
    UNIQUE(conversation_id, message_id)
);

-- 1. 核心查询索引：优化“查询某会话下未删除的消息，并按 message_id 排序”
-- 这个索引完美覆盖了最常见的列表查询和游标分页
CREATE INDEX IF NOT EXISTS idx_conv_del_msg
ON chat_messages(conversation_id, deleted_at, message_id);

-- 2. 系统提示词索引
CREATE INDEX IF NOT EXISTS idx_sys_prompt
ON chat_messages(prompt_id);

"#;

pub struct TableInit {
    pub table_name: &'static str,
    pub create_sql: &'static str,
}

pub static TABLES_NEEDED: [TableInit; 9] = [
    TableInit {
        table_name: SQLITE_OPTION_QUOTE_REALTIME_NAME,
        create_sql: SQLITE_OPTION_QUOTE_REALTIME,
    },
    TableInit {
        table_name: OPT_SYMBOL_NAME,
        create_sql: OPT_SYMBOL,
    },
    TableInit {
        table_name: BASE_FINANCIAL_DATA_NAME,
        create_sql: BASE_FINANCIAL_DATA,
    },
    TableInit {
        table_name: RATING_SUM_DATA_NAME,
        create_sql: RATING_SUM_DATA,
    },
    TableInit {
        table_name: SUB_RATING_DATA_NAME,
        create_sql: SUB_RATING_DATA,
    },
    TableInit {
        table_name: VALUATION_SUM_NAME,
        create_sql: VALUATION_SUM,
    },
    TableInit {
        table_name: SUB_VALUATION_NAME,
        create_sql: SUB_VALUATION,
    },
    TableInit {
        table_name: LB_AGENT_SET_CFG_NAME,
        create_sql: LB_AGENT_SET_CFG,
    },
    TableInit {
        table_name: CHAT_MESSAGE_TABLE_NAME,
        create_sql: CHAT_MESSAGE_TABLE,
    },
];
