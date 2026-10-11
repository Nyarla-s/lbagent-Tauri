use crate::ai_service::initializer::{
    get_models_or_empty, initialize_llm_cfg, API_KEYS,
};
use anyhow::{bail, Context, Result};

use serde::{Deserialize, Serialize};
use std::error::Error;

pub fn list_providers() -> Result<Vec<String>> {
    let providers: Vec<String> = API_KEYS.keys().cloned().collect();
    if providers.len() == 0 {
        bail!("no providers found, check keys.toml");
    }
    Ok(providers)
}

pub async fn list_model_by_provider(provider: &str) -> Result<Vec<String>> {
    initialize_llm_cfg().await?;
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

#[cfg(test)]
mod tests {
    use super::*;
}
