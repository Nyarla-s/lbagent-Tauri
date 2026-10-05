use crate::ai_service::structs::LLMConfig;
use anyhow::{Context, Result, bail};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::sync::LazyLock;
use tokio::sync::OnceCell;

pub static API_KEYS: LazyLock<HashMap<String, LLMConfig>> =
    LazyLock::new(|| load_api_key_from_env().expect("Failed to load API keys from env"));

pub static MODEL_LISTS: OnceCell<HashMap<String, Vec<String>>> = OnceCell::const_new();

pub fn get_models_or_empty(key: &str) -> Vec<String> {
    MODEL_LISTS
        .get()
        .and_then(|map| map.get(key))
        .cloned()
        .unwrap_or_default()
}

async fn fetch_models() -> Result<HashMap<String, Vec<String>>> {
    let mut res = HashMap::new();

    for (_key, cfg) in API_KEYS.iter() {
        let response = HTTP_CLIENT
            .get(&cfg.models_list_fetch_url)
            .header("Accept", "application/json")
            .header("Authorization", format!("Bearer {}", cfg.api_key))
            .send()
            .await?
            .error_for_status()?;

        let resp: ModelsResponse = response.json().await?;

        res.insert(
            cfg.provider_name.to_lowercase(),
            resp.data.into_iter().map(|model| model.id).collect(),
        );
    }

    Ok(res)
}

static HTTP_CLIENT: LazyLock<Client> = LazyLock::new(|| {
    Client::builder()
        .pool_max_idle_per_host(10)
        .build()
        .expect("Failed to build HTTP client")
});

pub async fn initialize_llm_cfg() -> Result<bool> {
    MODEL_LISTS.get_or_try_init(fetch_models).await?;
    Ok(true)
}

/// 外层包装结构体，用于映射 TOML 的根层级
#[derive(Debug, Deserialize)]
struct LLMCfgs {
    // 这里的字段名 `cfgs` 必须与 TOML 中的 `[[cfgs]]` 名称完全一致
    pub cfgs: Vec<LLMConfig>,
}

//  返回提供者和对应的配置
fn load_api_key_from_env() -> Result<HashMap<String, LLMConfig>> {
    let api_key_parent = dirs_next::home_dir()
        .context("Failed to get home directory")?
        .join(".lb_agent")
        .join("llm_key");
    let cfg_path = api_key_parent.join("keys.toml");

    let content = fs::read_to_string(&cfg_path)
        .with_context(|| format!("Error loading llm Key from {}", api_key_parent.display()))?;
    let app_config: LLMCfgs = toml::from_str(&content)?;
    let res: HashMap<String, LLMConfig> = app_config
        .cfgs
        .into_iter()
        .map(|c| (c.provider_name.clone(), c))
        .collect();
    Ok(res)
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ModelsResponse {
    pub object: String,
    pub data: Vec<Model>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Model {
    pub id: String,
    pub object: String,
    pub owned_by: String,
}
async fn fill_model_list(cfg: &LLMConfig) -> Result<String> {
    let client = Client::new();
    let token = "<TOKEN>";

    let response = client
        .get(&cfg.base_url)
        .header("Accept", "application/json")
        .bearer_auth(token)
        .send()
        .await?
        .error_for_status()?;

    // 异步读取并解析 JSON
    let models_response: ModelsResponse = response.json().await?;

    println!("{:#?}", models_response);

    Ok("ok".to_string())
}
#[cfg(test)]
mod tests {
    use super::*; // 引用当前文件的代码
    #[test]
    fn test_load_api_key_from_env() {
        let res = load_api_key_from_env().unwrap();
        for (provider, cfg) in res {
            println!("{} {:#?}", provider, cfg);
        }
    }

    #[tokio::test]
    async fn test_init_model_list() {
        let res = initialize_llm_cfg().await.unwrap();
        for (provider, models) in MODEL_LISTS.get().unwrap().iter() {
            println!("{} {:#?}", provider, models);
        }

        for (provider, cfg) in API_KEYS.iter() {
            println!("{} {:#?}", provider, cfg);
        }
    }
}
