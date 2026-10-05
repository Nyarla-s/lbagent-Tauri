use crate::ai_service::initializer::{
    API_KEYS, MODEL_LISTS, get_models_or_empty, initialize_llm_cfg,
};
use anyhow::{Context, Result, bail};
use reqwest::Client;
use rig::{client, completion, providers};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::env;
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




#[cfg(test)]
mod tests {
    use super::*;


}
