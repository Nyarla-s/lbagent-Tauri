use crate::ai_service::ai_repo::{
    save_chat_message,
};
use crate::ai_service::structs::{ChatMessageDbIn, ChatMessageDbOut, ConversationDBFull, ConversationResp, Prompt, PromptDBOut};
use crate::custom_err::apperror::AppError;
use crate::db_init::initializer_sq::get_db_pool;

use time::OffsetDateTime;


pub async fn save_single_chat_message(
    msg: &str,
    conversion_id: &str,
    role: &str,
    sys_prompt_id: i64,
) -> Result<ChatMessageDbOut, AppError> {
    let pool = get_db_pool();
    let mut tx_a = pool.begin().await?;
    let max_id: Option<(i64,)> =
        sqlx::query_as("SELECT MAX(message_id) FROM chat_messages WHERE conversation_id = ?1")
            .bind(conversion_id)
            .fetch_optional(&mut *tx_a)
            .await?;

    let next_message_id = max_id.map_or(0, |row| row.0 + 1);
    let now = OffsetDateTime::now_utc();
    let dbin: ChatMessageDbIn = ChatMessageDbIn {
        conversation_id: conversion_id.to_string(),
        message_id: next_message_id,
        message: msg.to_string(),
        role: role.to_string(),
        isolated: false,
        prompt_id: sys_prompt_id,
        created_at: now,
    };
    let res = save_chat_message(dbin, &mut *tx_a).await?;
    tx_a.commit().await?;
    Ok(res)
}

// pub async fn list_all_conversions() -> Result<Vec<ConversationResp>, AppError> {
//     let pool = get_db_pool();
//     let res:i32 = ConversationDBFull::get_all_active(pool)?;
//
//     Ok()
//
// }