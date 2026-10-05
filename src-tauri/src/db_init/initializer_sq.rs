use anyhow::{Result, bail};
use log::info;
use sqlx::sqlite::SqlitePoolOptions;
use sqlx::{Pool, Sqlite, SqlitePool};
use std::fs;
use std::sync::LazyLock;
use tokio::sync::OnceCell;
use crate::db_init::static_sql::TABLES_NEEDED;

pub static SQLITE_POOL: LazyLock<OnceCell<SqlitePool>> = LazyLock::new(|| OnceCell::new());
pub async fn init_sqlite() -> Result<String> {
    info!("init_sqlite");
    match create_db().await {
        Ok(_) => {
            info!("sqlite db ok");
        }
        Err(e) => {
            info!("sqlite db suck {}", e);
            bail!("db create error: {}", e);
        }
    };
    match create_all_tables().await {
        Ok(_) => {
            info!("sqlite create_tables ok");
            Ok("db table created".to_string())
        }
        Err(e) => {
            info!("sqlite create_tables suck {}", e);
            panic!("create_tables error: {}", e);
        }
    }
}
pub async fn create_db() -> Result<SqlitePool> {
    println!("Creating SQLite database");
    let home = dirs_next::home_dir().unwrap().join(".lb_agent");
    fs::create_dir_all(&home)?;

    let db_path = home.join("stock.db");
    let db_path_str = format!("sqlite:file:{}?mode=rwc", db_path.to_string_lossy());
    println!("db_url = {}", db_path_str);
    let res = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(&db_path_str)
        .await;
    match res {
        Ok(pool) => {
            SQLITE_POOL.get_or_init(|| async { pool.clone() }).await;
            Ok(pool)
        }
        Err(e) => bail!("failed create sqlite db, err is {}", e),
    }
}

pub async fn create_all_tables() -> Result<String> {
    println!("Creating tables...");
    let pool_res = SQLITE_POOL.get();
    println!("get pool...");
    let pool = match pool_res {
        Some(pool) => pool,
        _ => &create_db().await?,
    };
    println!("start create tables...");

    for table in TABLES_NEEDED.iter() {
        create_table(&pool.clone(), table.table_name, table.create_sql).await?;
    }

    Ok(String::from("all table created success"))
}

async fn create_table(pool: &Pool<Sqlite>, table_name: &str, table_sql: &str) -> Result<String> {
    let res = sqlx::query(table_sql).execute(pool).await;
    match res {
        Ok(_) => Ok(String::from("table_name success")),
        Err(e) => panic!("execute sqlite table_name failed: {:?}", e),
    }
}

#[cfg(test)]
mod tests {
    use crate::db_init::initializer_sq::{create_all_tables, create_db};
    #[tokio::test]
    async fn init_sqdb() {
        let res = create_db().await;
        match res {
            Ok(_) => {
                assert!(true)
            }
            Err(e) => {
                println!("err is {}", e);
                assert!(false)
            }
        }
    }

    #[tokio::test]
    async fn create_sql_table() {
        let res = create_all_tables().await;
        match res {
            Ok(_) => {
                assert!(true)
            }
            Err(e) => {
                println!("err is {}", e);
                assert!(false)
            }
        }
    }
}
