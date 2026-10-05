CREATE TABLE IF NOT EXISTS option_quote_realtime (
                                                    id                    INTEGER PRIMARY KEY AUTOINCREMENT,

    -- 标的本身
                                                     symbol                TEXT        NOT NULL,     -- 标的代码
                                                     last_done             TEXT,                     -- 最新价
                                                     prev_close            TEXT,                     -- 昨收价
                                                     open                  TEXT,                     -- 开盘价
                                                     high                  TEXT,                     -- 最高价
                                                     low                   TEXT,                     -- 最低价
                                                     timestamp             INTEGER,                  -- 最新成交时间戳(int64)
                                                     volume                INTEGER,                  -- 成交量(int64)
                                                     turnover              TEXT,                     -- 成交额
                                                     trade_status          INTEGER,                  -- 标的交易状态(int32)

    -- 期权扩展行情 option_extend
                                                     option_implied_volatility   TEXT,               -- 隐含波动率
                                                     option_open_interest        INTEGER,            -- 未平仓数(int64)
                                                     option_expiry_date          TEXT,               -- 到期日 YYMMDD
                                                     option_strike_price         TEXT,               -- 行权价
                                                     option_contract_multiplier  TEXT,               -- 合约乘数
                                                     option_contract_type        TEXT,               -- 期权类型 A/U
                                                     option_contract_size        TEXT,               -- 合约规模
                                                     option_direction            TEXT,               -- 方向 P/C
                                                     option_historical_volatility TEXT,              -- 正股历史波动率
                                                     option_underlying_symbol    TEXT                -- 正股标的代码
);



CREATE TABLE IF NOT EXISTS news_items (
                                          id              TEXT    PRIMARY KEY,   -- 原始为字符串，这里直接存 TEXT
                                          title           TEXT    NOT NULL,
                                          description     TEXT    NOT NULL,
                                          url             TEXT    NOT NULL,
                                          published_at    INTEGER NOT NULL,      -- Unix 时间戳（秒）
                                          comments_count  INTEGER NOT NULL DEFAULT 0,
                                          likes_count     INTEGER NOT NULL DEFAULT 0,
                                          shares_count    INTEGER NOT NULL DEFAULT 0
);


CREATE TABLE base_financial_data (
                                     id INTEGER PRIMARY KEY AUTOINCREMENT,
                                     symbol TEXT NOT NULL,           -- 标的代码
                                     save_time INTEGER NOT NULL,     -- 保存时间（Unix 时间戳）
                                     kind TEXT NOT NULL,             -- 类别: bs, cf, is 等
                                     indicator TEXT NOT NULL,        -- 指标
                                     industry_ranking TEXT,          -- 行业排名
                                     currency TEXT,                  -- 货币
                                     period TEXT NOT NULL,           -- 报告期标签
                                     year INTEGER,                   -- 财政年度
                                     quarter_str TEXT,
                                     fp_end TEXT,                    -- 报告期结束时间戳
                                     value TEXT,                     -- 报告值，Decimal 用字符串存储
                                     ratio TEXT,                     -- 比率值，Decimal 用字符串存储
                                     percent BOOLEAN NOT NULL,       -- 比率值是否为百分比
                                     yoy TEXT                        -- 同比增长率，Decimal 用字符串存储
);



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

-- 创建索引以优化查询。
-- 由于 stock_rating_key 是连接主表（StockRatings）的关键外键，建立索引是必须的。
CREATE UNIQUE INDEX IF NOT EXISTS idx_sub_stock_rating_key
    ON sub_stock_ratings (stock_rating_key);

-- 如果你经常根据 rating_type 进行过滤，也可以增加一个普通索引
CREATE INDEX IF NOT EXISTS idx_sub_rating_type ON sub_stock_ratings (rating_type);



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


CREATE TABLE IF NOT EXISTS sub_valuation (
                                       symbol TEXT NOT NULL,
                                       kind TEXT NOT NULL,
                                       timestamp TEXT NOT NULL,
                                       value TEXT,
                                       PRIMARY KEY (symbol, kind, timestamp)
);
