use crate::ai_service::methods::{
    add_prompt, chat_with_agent_competition, get_all_prompt_from_db, list_model_by_provider,
    list_providers,
};
use crate::ai_service::structs::{BackMessage, ChatRequestDto, ChatState, ConversationResp, Prompt};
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
pub async fn get_all_prompts() -> Result<Vec<Prompt>, ErrorResponse> {
    get_all_prompt_from_db().await.map_err(ErrorResponse::from)
}

// #[tauri::command]
// pub async fn get_all_conversions() -> Result<Vec<ConversationResp>, ErrorResponse> {
//
// }