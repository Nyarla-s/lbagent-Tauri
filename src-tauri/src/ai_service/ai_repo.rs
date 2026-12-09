use crate::ai_service::structs::{
    ChatMessageDbIn, ChatMessageDbOut, ConversationDBFull, PromptDBOut,
};
use sqlx::{Pool, QueryBuilder, Sqlite, SqliteConnection, SqlitePool};
use time::OffsetDateTime;

pub async fn save_chat_message(
    msg_obj: ChatMessageDbIn,
    conn: &mut SqliteConnection,
) -> Result<ChatMessageDbOut, sqlx::Error> {
    let sql = r#"
        INSERT INTO chat_messages (
            conversation_id, message_id, message, role, isolated, prompt_id, created_at
        )
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
         RETURNING
            id,
            conversation_id,
            message_id,
            message,
            role,
            prompt_id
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

pub async fn get_messages_by_conversation_id(
    conversation_id: &str,
    pool: &SqlitePool,
) -> Result<Vec<ChatMessageDbOut>, sqlx::Error> {
    let sql = r#"
        SELECT
            id,
            conversation_id,
            message_id,
            message,
            role,
            prompt_id
        FROM chat_messages
        WHERE conversation_id = ?1 AND deleted_at IS NULL
        ORDER BY created_at ASC
    "#;

    let messages = sqlx::query_as::<_, ChatMessageDbOut>(sql)
        .bind(conversation_id)
        .fetch_all(pool)
        .await?;

    Ok(messages)
}

pub async fn update_prompt_by_id(
    pool: &SqlitePool,
    id: i64,
    name: &str,
    summary: &str,
    content: &str,
    deleted_at: Option<OffsetDateTime>,
) -> Result<PromptDBOut, sqlx::Error> {
    // 使用 RETURNING 语法，在更新的同时直接返回更新后的行，避免了一次额外的 SELECT 查询
    let updated_prompt = sqlx::query_as::<_, PromptDBOut>(
        "UPDATE prompts
         SET name = ?, summary = ?, content = ?, deleted_at = ?
         WHERE id = ?
         RETURNING id, name, summary, content",
    )
    .bind(name)
    .bind(summary)
    .bind(content)
    .bind(deleted_at)
    .bind(id)
    .fetch_one(pool)
    .await?;

    Ok(updated_prompt)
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
pub async fn get_prompt_by_id(
    pool: &Pool<Sqlite>,
    id: i64,
) -> Result<Option<PromptDBOut>, sqlx::Error> {
    let prompt = sqlx::query_as::<_, PromptDBOut>(
        "SELECT id, name, summary, content FROM prompts WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(prompt)
}

/// 根据 name 查找 prompt
pub async fn get_prompt_by_name(
    pool: &Pool<Sqlite>,
    name: &str,
) -> Result<Option<PromptDBOut>, sqlx::Error> {
    let prompt = sqlx::query_as::<_, PromptDBOut>(
        "SELECT id, name, summary, content FROM prompts WHERE name = ?",
    )
    .bind(name)
    .fetch_optional(pool)
    .await?;

    Ok(prompt)
}

pub async fn del_prompt_by_name_physic(pool: &Pool<Sqlite>, name: &str) -> Result<i64, sqlx::Error> {
    let result = sqlx::query("DELETE FROM prompts WHERE name = ?")
        .bind(name)
        .execute(pool)
        .await?;

    Ok(result.rows_affected() as i64)
}

/// 全量获取所有 prompt 记录
pub async fn get_all_prompts(pool: &Pool<Sqlite>) -> Result<Vec<PromptDBOut>, sqlx::Error> {
    let prompts = sqlx::query_as::<_, PromptDBOut>(
        "SELECT id, name, summary, content FROM prompts WHERE deleted_at IS NULL ORDER BY id ASC",
    )
    .fetch_all(pool)
    .await?;

    Ok(prompts)
}

impl ConversationDBFull {
    /// 1. 获取所有没有被删除的 Conversation (按创建时间倒序排列)
    pub async fn get_all_active(pool: &SqlitePool) -> Result<Vec<Self>, sqlx::Error> {
        let conversations = sqlx::query_as::<_, Self>(
            r#"
            SELECT id, conversation_id, name, isolated, created_at, deleted_at
            FROM conversation
            WHERE deleted_at IS NULL
            ORDER BY created_at DESC
            "#,
        )
        .fetch_all(pool)
        .await?;

        Ok(conversations)
    }

    /// 2. 根据 id 获取 Conversation (仅获取未删除的)
    pub async fn get_by_id(pool: &SqlitePool, id: i64) -> Result<Option<Self>, sqlx::Error> {
        let conversation = sqlx::query_as::<_, Self>(
            r#"
            SELECT id, conversation_id, name, isolated, created_at, deleted_at
            FROM conversation
            WHERE id = ? AND deleted_at IS NULL
            "#,
        )
        .bind(id)
        .fetch_optional(pool)
        .await?;

        Ok(conversation)
    }

    /// 3. 根据 conversation_id 获取 Conversation (仅获取未删除的)
    pub async fn get_by_conversation_id(
        pool: &SqlitePool,
        conversation_id: &str,
    ) -> Result<Option<Self>, sqlx::Error> {
        let conversation = sqlx::query_as::<_, Self>(
            r#"
            SELECT id, conversation_id, name, isolated, created_at, deleted_at
            FROM conversation
            WHERE conversation_id = ? AND deleted_at IS NULL
            "#,
        )
        .bind(conversation_id)
        .fetch_optional(pool)
        .await?;

        Ok(conversation)
    }

    /// 3. 根据 id 修改 name
    /// 返回 bool：true 表示更新成功，false 表示未找到该记录或记录已被删除
    pub async fn update_name(
        pool: &SqlitePool,
        id: i64,
        new_name: &str,
    ) -> Result<bool, sqlx::Error> {
        let result = sqlx::query(
            r#"
            UPDATE conversation
            SET name = ?
            WHERE id = ? AND deleted_at IS NULL
            "#,
        )
        .bind(new_name)
        .bind(id)
        .execute(pool)
        .await?;

        // rows_affected() > 0 表示实际更新了至少一行数据
        Ok(result.rows_affected() > 0)
    }

    /// 4. 根据 id 设置删除时间 (软删除)
    /// 返回 bool：true 表示删除成功
    pub async fn soft_delete(pool: &SqlitePool, id: i64) -> Result<bool, sqlx::Error> {
        let now = OffsetDateTime::now_utc();

        let result = sqlx::query(
            r#"
            UPDATE conversation
            SET deleted_at = ?
            WHERE id = ? AND deleted_at IS NULL
            "#,
        )
        .bind(now)
        .bind(id)
        .execute(pool)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn soft_delete_by_lists(
        pool: &SqlitePool,
        ids: Vec<i64>,
    ) -> Result<u64, sqlx::Error> {
        if ids.is_empty() {
            return Ok(0);
        }

        let now = OffsetDateTime::now_utc();

        let mut builder: QueryBuilder<sqlx::Sqlite> =
            QueryBuilder::new("UPDATE conversation SET deleted_at = ");

        builder.push_bind(now);
        builder.push(" WHERE deleted_at IS NULL AND id IN (");

        // 动态拼接占位符: ?, ?, ? ...
        let mut separated = builder.separated(", ");
        for id in &ids {
            separated.push_bind(id);
        }
        separated.push_unseparated(")");

        let result = builder.build().execute(pool).await?;

        Ok(result.rows_affected())
    }

    /// 5. 插入新的 Conversation 并返回完整对象
    pub async fn insert_and_return(
        pool: &SqlitePool,
        conversation_id: &str,
        name: &str,
    ) -> Result<Self, sqlx::Error> {
        let now = OffsetDateTime::now_utc();

        let conversation = sqlx::query_as::<_, Self>(
            r#"
            INSERT INTO conversation (conversation_id, name, created_at)
            VALUES (?, ?, ?)
            ON CONFLICT(conversation_id) DO UPDATE SET
                name = excluded.name
            RETURNING id, conversation_id, name, isolated, created_at, deleted_at
            "#,
        )
        .bind(conversation_id)
        .bind(name)
        .bind(now)
        .fetch_one(pool)
        .await?;

        Ok(conversation)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
}
