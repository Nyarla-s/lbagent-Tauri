use crate::ai_service::structs::{ChatMessageDbIn, ChatMessageDbOut, Prompt, PromptDBOut};
use crate::db_init::initializer_sq::get_db_pool;
use log::info;
use sqlx::{Pool, Sqlite, SqliteConnection, SqlitePool};
use time::OffsetDateTime;

pub async fn save_chat_message(
    msg_obj: ChatMessageDbIn,
    conn: &mut SqliteConnection,
) -> Result<ChatMessageDbOut, sqlx::Error> {
    let sql = r#"
        INSERT INTO chat_messages (
            conversation_id, message_id, message, role, isolated, prompt_id, created_at
        )
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)
         RETURNING
            id,
            conversation_id,
            message_id,
            message,
            role,
            prompt_id,
    "#;

    let inserted_msg = sqlx::query_as::<_, ChatMessageDbOut>(sql)
        .bind(msg_obj.conversation_id)
        .bind(msg_obj.message_id)
        .bind(msg_obj.message)
        .bind(msg_obj.role)
        .bind(msg_obj.isolated)
        .bind(msg_obj.prompt_id)
        .bind(msg_obj.created_at)
        .fetch_one(conn)
        .await?;

    Ok(inserted_msg)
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
         RETURNING id, name, summary, content",
    )
    .bind(name)
    .bind(summary)
    .bind(content)
    .bind(id)
    .fetch_one(pool)
    .await?;

    Ok(updated_prompt)
}

pub async fn get_a_prompt(id: i64, pool: &SqlitePool) -> Result<PromptDBOut, sqlx::Error> {
    Ok(get_prompt_by_id(pool, id).await?)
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

#[cfg(test)]
mod tests {
    use super::*;
}
