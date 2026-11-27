use crate::ai_service::methods::{
    add_or_update_llm_cfg, add_prompt, cancel_request, chat_with_agent_competition, delete_prompt,
    delete_selected_conversions, get_all_msgs, get_all_prompt_from_db, list_all_conversions,
    list_model_by_provider, list_providers,
};
use crate::ai_service::structs::{
    BackMessage, ChatRequestDto, ChatState, ConversationResp, LLMConfigIn, Prompt,
};
use crate::custom_err::apperror::ErrorResponse;

use tauri::State;

#[tauri::command]
pub async fn list_ai_providers() -> Result<Vec<String>, ErrorResponse> {
    list_providers().map_err(ErrorResponse::from)
}

#[tauri::command]
pub async fn list_llm_by_provider(provider: String) -> Result<Vec<String>, ErrorResponse> {
    list_model_by_provider(provider.as_str())
        .await
        .map_err(ErrorResponse::from)
}

#[tauri::command]
pub async fn chat_with_agent_comp(
    all_message: State<'_, ChatState>,
    chat_payload: ChatRequestDto,
) -> Result<BackMessage, ErrorResponse> {
    chat_with_agent_competition(all_message, chat_payload)
        .await
        .map_err(ErrorResponse::from)
}

#[tauri::command]
pub async fn add_or_update_a_prompt(prompt_payload: Prompt) -> Result<i64, ErrorResponse> {
    add_prompt(&prompt_payload)
        .await
        .map_err(ErrorResponse::from)
}

#[tauri::command]
pub async fn delete_a_prompt(prompt_payload: Prompt) -> Result<i64, ErrorResponse> {
    delete_prompt(&prompt_payload)
        .await
        .map_err(ErrorResponse::from)
}

#[tauri::command]
pub async fn get_all_prompts() -> Result<Vec<Prompt>, ErrorResponse> {
    get_all_prompt_from_db().await.map_err(ErrorResponse::from)
}

#[tauri::command]
pub async fn get_all_conversions() -> Result<Vec<ConversationResp>, ErrorResponse> {
    list_all_conversions().await.map_err(ErrorResponse::from)
}

#[tauri::command]
pub async fn delete_conversions(list: Vec<i64>) -> Result<u64, ErrorResponse> {
    delete_selected_conversions(list)
        .await
        .map_err(ErrorResponse::from)
}

#[tauri::command]
pub async fn get_all_msg_same_con(
    id: String,
    all_message: State<'_, ChatState>,
) -> Result<Vec<BackMessage>, ErrorResponse> {
    get_all_msgs(&*id, all_message)
        .await
        .map_err(ErrorResponse::from)
}

#[tauri::command]
pub async fn cancel_current_chat(
    con_id: String,
    all_message: State<'_, ChatState>,
) -> Result<String, ErrorResponse> {
    cancel_request(&*con_id, all_message)
        .await
        .map_err(ErrorResponse::from)
}

#[tauri::command]
pub async fn add_update_llm_provider(con_id: LLMConfigIn) -> Result<String, ErrorResponse> {
    add_or_update_llm_cfg(&con_id)
        .await
        .map_err(ErrorResponse::from)
}
