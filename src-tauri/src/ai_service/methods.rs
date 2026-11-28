use crate::ai_service::initializer::{
    get_models_or_empty, initialize_llm_cfg, API_KEYS, MODEL_LISTS,
};
use std::fmt::format;
use std::fs;

use crate::ai_service::ai_db_service::save_single_chat_message;
use crate::ai_service::ai_repo::{
    del_prompt_by_name, get_all_prompts, get_messages_by_conversation_id, get_prompt_by_name,
    insert_prompt, update_prompt_by_id,
};
use crate::ai_service::structs::{
    BackMessage, ChatRequestDto, ChatState, ConversationDBFull, ConversationResp, LLMConfigIn,
    Prompt, SimpleMessage,
};
use crate::custom_err::apperror::AppError;
use crate::db_init::initializer_sq::get_db_pool;
use log::{debug, info};
use parking_lot::RwLock;
use rig::AgentBuilder;
use rig_core::providers::openai::OpenAIConfig;
use serde::{Deserialize, Serialize};
use serde_json::json;
use tauri::State;
use time::OffsetDateTime;
use tokio_util::sync::CancellationToken;
use toml_edit::{ArrayOfTables, DocumentMut, Item, Table, Value};

pub fn list_providers() -> Result<Vec<String>, AppError> {
    let providers: Vec<String> = API_KEYS.read().keys().cloned().collect();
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

fn save_msg_in_state(msg: String, con_id: &str, role: &str, all_message: &State<'_, ChatState>) {
    let mut current_msgs = all_message.history.lock();
    current_msgs
        .entry(con_id.to_string())
        .or_insert_with(Vec::new)
        .push(SimpleMessage {
            role: role.to_string(),
            content: msg.to_string(),
        });
}

pub async fn cancel_request(
    con_id: &str,
    chat_state: State<'_, ChatState>,
) -> Result<String, AppError> {
    let token = chat_state.cancel_token.lock().remove(con_id);
    if let Some(token) = token {
        token.cancel();
        Ok("canceled".to_string())
    } else {
        Ok("chat completed, not canceled".to_string())
    }
}

pub async fn chat_with_agent_competition(
    all_message: State<'_, ChatState>,
    chat_payload: ChatRequestDto,
) -> Result<BackMessage, AppError> {
    info!("chat_payload {:?}", chat_payload);

    let cancel_token = CancellationToken::new();
    {
        let mut cancel_token_map = all_message.cancel_token.lock();
        cancel_token_map.insert(chat_payload.conversion_id.clone(), cancel_token.clone());
    }
    {
        save_msg_in_state(
            chat_payload.user_message.clone(),
            &*chat_payload.conversion_id,
            "user",
            &all_message,
        )
    }

    let tmp = chat_payload.clone();
    info!("chat_with_agent_comp, arg {:?} ", tmp);

    let _former_msg_id = save_single_chat_message(
        &*chat_payload.user_message,
        &*chat_payload.conversion_id,
        "user",
        chat_payload.sys_prompt_id,
    )
    .await?;
    let provider = chat_payload.provider.clone();
    let cfg = API_KEYS.read().get(&provider).cloned();
    if cfg.is_none() {
        return Err(AppError::ValidationError(format!(
            "not configured provider {}",
            provider
        )));
    }
    info!("chat_with_agent_comp arg {:?}", tmp);
    let all_msg = {
        let mut lock = all_message.history.lock();
        json!(lock
            .get(&chat_payload.conversion_id)
            .cloned()
            .unwrap_or_default())
        .to_string()
    };

    let config = cfg.clone().unwrap();
    let key = config.api_key.clone();
    let base = config.base_url.clone();
    let config = OpenAIConfig::new(key).with_base_url(base).client();
    let model = config.completion(chat_payload.model_name);

    let prompt = chat_payload.sys_prompt.clone();
    let pool = get_db_pool();

    let conv = if chat_payload.id.is_none() {
        let agent = AgentBuilder::new(model.clone())
            .preamble("你是一个非常善于总结概括的语言大师,将收到的这句话尽量总结概括到8个字")
            .build();
        debug!("gen title start ");
        let answer = agent
            .prompt(chat_payload.user_message.clone())
            .await
            .map_err(|e| AppError::ThirdPartyAiError(format!("prompt err{}", e)))?;
        info!(
            "ConversationDBFull saving start {} ",
            chat_payload.conversion_id
        );
        let con = ConversationDBFull::insert_and_return(
            pool,
            &*chat_payload.conversion_id,
            &*answer.output(),
        )
        .await?;
        debug!("con iis {:?}", con);
        Some(ConversationResp {
            id: con.id,
            conversation_id: con.conversation_id,
            name: con.name,
            created_at: con.created_at,
        })
    } else {
        None
    };

    let agent = AgentBuilder::new(model).preamble(&*prompt).build();
    debug!("start ask ai ");
    let result = tokio::select! {
        res = agent.prompt(all_msg) => {
            res.map_err(|e| AppError::ThirdPartyAiError(format!("prompt err: {}", e)))
        }
        _ = cancel_token.cancelled() => {
            Err(AppError::RequestCancelled)
        }
    };

    all_message
        .cancel_token
        .lock()
        .remove(&chat_payload.conversion_id);

    let answer = result?;
    // answer.usage
    debug!(
        " ------------------------------------------------------answer {:?} ",
        answer
    );

    {
        let mut current_msgs = all_message.history.lock();
        current_msgs
            .entry(chat_payload.conversion_id.clone())
            .or_insert_with(Vec::new)
            .push(SimpleMessage {
                role: "assistant".to_string(),
                content: answer.output().clone(),
            });
    }

    {
        save_msg_in_state(
            answer.output().clone(),
            &*chat_payload.conversion_id,
            "assistant",
            &all_message,
        )
    }

    let former_msg = save_single_chat_message(
        &*answer.output(),
        &*chat_payload.conversion_id,
        "assistant",
        chat_payload.sys_prompt_id,
    )
    .await?;

    let res = BackMessage {
        msg: answer.output(),
        id: former_msg.id,
        role: "assistant".to_string(),
        conversation: conv,
    };
    info!("back message {:?}", res);
    Ok(res)
}

pub async fn add_prompt(prompt_pay_load: &Prompt) -> Result<i64, AppError> {
    let pool = get_db_pool();
    if let Some(id_up) = prompt_pay_load.id {
        let res = update_prompt_by_id(
            pool,
            id_up,
            &prompt_pay_load.name,
            &prompt_pay_load.summary,
            &prompt_pay_load.content,
            None,
        )
        .await?;
        Ok(res.id)
    } else {
        let former_prompt = get_prompt_by_name(pool, &prompt_pay_load.name).await?;

        if let Some(f_prompt) = former_prompt {
            let _ = update_prompt_by_id(
                pool,
                f_prompt.id,
                &format!("{}-{}", f_prompt.name, OffsetDateTime::now_utc()),
                &prompt_pay_load.summary,
                &prompt_pay_load.content,
                Some(OffsetDateTime::now_utc()),
            )
            .await?;
        };

        let res = insert_prompt(
            pool,
            &prompt_pay_load.name,
            &prompt_pay_load.summary,
            &prompt_pay_load.content,
        )
        .await?;
        Ok(res)
    }
}

pub async fn delete_prompt(prompt_pay_load: &Prompt) -> Result<i64, AppError> {
    info!("delete_prompt {:?}", prompt_pay_load);
    let pool = get_db_pool();
    if let Some(id_up) = prompt_pay_load.id {
        let res = update_prompt_by_id(
            pool,
            id_up,
            &*prompt_pay_load.name,
            &*prompt_pay_load.summary,
            &*prompt_pay_load.content,
            Some(OffsetDateTime::now_utc()),
        )
        .await?;
        Ok(res.id)
    } else {
        Ok(0)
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

pub async fn list_all_conversions() -> Result<Vec<ConversationResp>, AppError> {
    let pool = get_db_pool();
    let res = ConversationDBFull::get_all_active(pool).await?;

    Ok(res
        .iter()
        .map(|item| ConversationResp {
            id: item.id,
            conversation_id: item.conversation_id.clone(),
            name: item.name.clone(),
            created_at: item.created_at,
        })
        .collect())
}

pub async fn delete_selected_conversions(list: Vec<i64>) -> Result<u64, AppError> {
    let pool = get_db_pool();
    Ok(ConversationDBFull::soft_delete_by_lists(pool, list).await?)
}

pub async fn get_all_msgs(
    con_id: &str,
    all_message: State<'_, ChatState>,
) -> Result<Vec<BackMessage>, AppError> {
    let pool = get_db_pool();
    let con = ConversationDBFull::get_by_conversation_id(pool, con_id).await?;
    if con.is_none() {
        return Ok(Vec::new());
    }

    let msgs = get_messages_by_conversation_id(con_id, pool).await?;
    let simples = msgs
        .iter()
        .map(|msg| SimpleMessage {
            role: msg.role.clone(),
            content: msg.message.clone(),
        })
        .collect::<Vec<SimpleMessage>>();
    {
        let mut history = all_message.history.lock();
        let _ = history.insert(con_id.to_string(), simples);
    }
    Ok(msgs
        .iter()
        .map(|item| BackMessage {
            msg: item.message.clone(),
            id: item.id,
            role: item.role.clone(),
            conversation: None,
        })
        .collect())
}

pub async fn add_or_update_llm_cfg(cfg: &LLMConfigIn) -> Result<String, AppError> {
    let config_dir = dirs_next::home_dir()
        .ok_or_else(|| AppError::ParseError("无法获取用户主目录".to_string()))?
        .join(".lb_agent")
        .join("llm_key");

    fs::create_dir_all(&config_dir)?;

    let config_path = config_dir.join("keys.toml");
    let temp_path = config_path.with_extension("tmp");
    let bak_path = config_path.with_extension("bak");

    let content = fs::read_to_string(&config_path).unwrap_or_default();
    let mut doc = content
        .parse::<DocumentMut>()
        .map_err(|e| AppError::ParseError(format!("load toml cfg failed: {}", e)))?;

    let p_name = cfg.provider_name.trim().to_lowercase();
    let mut found = false;

    let create_new_table = |c: &LLMConfigIn| {
        let mut table = Table::new();
        table["api_key"] = Item::Value(Value::from(c.api_key.trim()));
        table["base_url"] = Item::Value(Value::from(c.base_url.trim()));
        table["provider_name"] = Item::Value(Value::from(c.provider_name.trim()));

        if let Some(model_list_url) = &c.models_list_fetch_url {
            table["models_list_fetch_url"] = Item::Value(Value::from(model_list_url.trim()));
        }

        if let Some(completions_url) = &c.completions_url {
            table["completions_url"] = Item::Value(Value::from(completions_url.trim()));
        }

        table
    };

    if let Some(cfgs_array) = doc
        .get_mut("cfgs")
        .and_then(|item| item.as_array_of_tables_mut())
    {
        for table in cfgs_array.iter_mut() {
            let is_match = table
                .get("provider_name")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_lowercase() == p_name)
                .unwrap_or(false);

            if is_match {
                set_value_preserve_decor(table, "api_key", Value::from(cfg.api_key.trim()));
                set_value_preserve_decor(table, "base_url", Value::from(cfg.base_url.trim()));

                if let Some(model_list_url) = &cfg.models_list_fetch_url {
                    set_value_preserve_decor(
                        table,
                        "models_list_fetch_url",
                        Value::from(model_list_url.trim()),
                    );
                }

                if let Some(completions_url) = &cfg.completions_url {
                    set_value_preserve_decor(
                        table,
                        "completions_url",
                        Value::from(completions_url.trim()),
                    );
                }

                found = true;
                break;
            }
        }

        if !found {
            cfgs_array.push(create_new_table(cfg));
        }
    } else {
        // 如果文档中根本没有 [[cfgs]]，则初始化一个
        let mut array = ArrayOfTables::new();
        array.push(create_new_table(cfg));
        doc["cfgs"] = Item::ArrayOfTables(array);
    }

    let new_content = doc.to_string();

    // 保存临时文件
    fs::write(&temp_path, new_content)?;

    // 备份源文件
    if config_path.exists() {
        let _ = fs::copy(&config_path, &bak_path);
    }

    if let Err(_) = fs::rename(&temp_path, &config_path) {
        if config_path.exists() {
            let _ = fs::remove_file(&config_path);
        }
        fs::rename(&temp_path, &config_path)?;
    }

    reload_all_config().await?;

    Ok("success".to_string())
}

/// 写入值时，如果 key 已存在，保留其原有的注释(decor)和前缀空白
fn set_value_preserve_decor(table: &mut Table, key: &str, new_value: Value) {
    if let Some(existing) = table.get_mut(key) {
        // key 已存在：保留原有 decor（注释、前缀空白等）
        if let Some(val) = existing.as_value_mut() {
            let decor = val.decor().clone();
            *val = new_value;
            *val.decor_mut() = decor;
        } else {
            // 如果原来不是 value（不太可能），直接覆盖
            table[key] = Item::Value(new_value);
        }
    } else {
        // key 不存在：直接插入
        table[key] = Item::Value(new_value);
    }
}

pub async fn reload_all_config() -> Result<(), AppError> {
    let new_keys = crate::ai_service::initializer::load_api_key_from_env()?;
    {
        let mut guard = API_KEYS.write();
        *guard = new_keys;
    }

    let new_models = crate::ai_service::initializer::fetch_models().await?;

    if let Some(models_lock) = MODEL_LISTS.get() {
        let mut guard = models_lock.write();
        *guard = new_models;
    } else {
        let _ = MODEL_LISTS
            .get_or_init(|| async { RwLock::new(new_models) })
            .await;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
}
