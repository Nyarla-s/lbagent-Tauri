use crate::ai_service::initializer::{get_models_or_empty, initialize_llm_cfg, API_KEYS};

use crate::ai_service::ai_db_service::save_single_chat_message;
use crate::ai_service::ai_repo::{get_all_prompts, insert_prompt, update_prompt_by_id};
use crate::ai_service::structs::{BackMessage, ChatRequestDto, ChatState, Prompt, SimpleMessage};
use crate::custom_err::apperror::AppError;
use crate::db_init::initializer_sq::get_db_pool;
use log::info;
use parking_lot::Mutex as ParkingLock;
use rig::AgentBuilder;
use rig_core::providers::openai::OpenAIConfig;
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use std::error::Error;
use tauri::State;
use time::OffsetDateTime;

pub fn list_providers() -> Result<Vec<String>, AppError> {
    let providers: Vec<String> = API_KEYS.keys().cloned().collect();
    if providers.len() == 0 {
        return Err(AppError::ValidationError(
            "no providers found, check keys.toml".to_string(),
        ));
    }
    Ok(providers)
}

pub async fn list_model_by_provider(provider: &str) -> Result<Vec<String>, AppError> {
    let _ = initialize_llm_cfg().await;
    Ok(get_models_or_empty(provider.to_lowercase().as_str()))
}

// over design, as build a new agent consume much less time than first token appear.

// use rig::providers::openai::wire::OpenAiWire;
// use rig::providers::openai::OpenAIConfig;
// use rig_core::Model;

// pub fn get_openai_like_completion_model(provider: &str, model_name: &str) -> Result<Model<OpenAiWire>> {
//     let key = format!("{}-{}", provider, model_name,);
//     if let Some(agent) = {
//         let guard = CACHED_OPENAI_LIKE_DEFAULT_AGENT.read();
//         guard.get(&key).cloned()
//     } {
//         return Ok(agent);
//     }
//
//     if LLM_DIALECTS.get(provider).is_none()
//         || get_models_or_empty(&provider.to_lowercase()).is_empty()
//     {
//         bail!(
//             "combine of provider {} and model {} not found",
//             provider,
//             model_name
//         );
//     }
//
//     let mut write_guard = CACHED_OPENAI_LIKE_DEFAULT_AGENT.write();
//
//     if let Some(agent) = write_guard.get(&key).cloned() {
//         return Ok(agent);
//     }
//     let dialect = LLM_DIALECTS.get(provider).unwrap();
//     let res = OpenAIConfig::from_env_with(&dialect)?.client();
//     let agent: Model<OpenAiWire> = res.completion(model_name);
//
//     let agent_to_return = agent.clone();
//     write_guard.insert(key, agent);
//
//     Ok(agent_to_return)
// }

pub async fn chat_with_agent_competition(
    all_message: State<'_, ChatState>,
    chat_payload: ChatRequestDto,
) -> Result<BackMessage, AppError> {
    {
        let mut current_msgs = all_message.history.lock();
        current_msgs
            .entry(chat_payload.conversion_id.clone())
            .or_insert_with(Vec::new)
            .push(SimpleMessage {
                role: "user".to_string(),
                content: chat_payload.sys_prompt.clone(),
            });
    }
    let tmp = chat_payload.clone();
    info!("chat_with_agent_comp, arg {:?} ", tmp);

    let former_msg_id = save_single_chat_message(
        &*chat_payload.user_message,
        &*chat_payload.conversion_id,
        "user",
        chat_payload.sys_prompt_id,
    )
    .await?;
    let provider = chat_payload.provider.clone();
    let cfg = API_KEYS.get(&provider);
    if cfg.is_none() {
        return Err(return Err(AppError::ValidationError(format!(
            "not configured provider {}",
            provider
        ))));
    }
    info!("chat_with_agent_comp arg {:?}", tmp);
    let config = cfg.clone().unwrap();
    let key = config.api_key.clone();
    let base = config.base_url.clone();
    let config = OpenAIConfig::new(key).with_base_url(base).client();
    let model = config.completion(chat_payload.model_name);

    let prompt = chat_payload.sys_prompt.clone();

    let agent = AgentBuilder::new(model).preamble(&*prompt).build();

    let answer = agent
        .prompt(&chat_payload.user_message)
        .await
        .map_err(|e| AppError::ThirdPartyAiError(format!("prompt err{}", e)))?;

    let former_msg = save_single_chat_message(
        &*answer.output(),
        &*chat_payload.conversion_id,
        "assistant",
        chat_payload.sys_prompt_id,
    )
    .await?;
    Ok(BackMessage {
        msg: answer.output(),
        id: former_msg.id,
        role: "assistant".to_string(),
    })
}

pub async fn add_prompt(prompt_pay_load: &Prompt) -> Result<i64, AppError> {
    let pool = get_db_pool();
    if let Some(id_up) = prompt_pay_load.id {
        let res = update_prompt_by_id(
            pool,
            id_up,
            &*prompt_pay_load.name,
            &*prompt_pay_load.summary,
            &*prompt_pay_load.content,
        )
        .await?;
        Ok(res.id)
    } else {
        let res = insert_prompt(
            pool,
            &*prompt_pay_load.name,
            &*prompt_pay_load.summary,
            &*prompt_pay_load.content,
        )
        .await?;
        Ok(res)
    }
}

pub async fn get_all_prompt_from_db() -> Result<Vec<Prompt>, AppError> {
    let pool = get_db_pool();
    let raw_list = get_all_prompts(pool).await?;
    let res: Vec<Prompt> = raw_list
        .iter()
        .map(|item| Prompt {
            id: Option::from(item.id),
            name: item.name.clone(),
            summary: item.summary.clone(),
            content: item.content.clone(),
        })
        .collect();
    Ok(res)
}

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

/// 3. 根据 id 修改 name
/// 返回 bool：true 表示更新成功，false 表示未找到该记录或记录已被删除
pub async fn update_name(pool: &SqlitePool, id: i64, new_name: &str) -> Result<bool, sqlx::Error> {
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

#[cfg(test)]
mod tests {
    use super::*;
}
