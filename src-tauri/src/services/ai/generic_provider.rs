use async_trait::async_trait;
use serde_json::Value;
use std::collections::HashMap;

use crate::constants::DEFAULT_MAX_TOKENS;
use crate::traits::base::ProviderTrait;

pub trait ProviderSettings: Send + Sync {
  fn url_template(&self) -> String;
  fn body_builder(&self, prompt: &str) -> Value;
  fn response_path(&self) -> Vec<&str>;
  fn headers(&self) -> HashMap<&str, String>;
  fn provider_name(&self) -> &'static str;
}

pub struct GenericAiProvider<T: ProviderSettings> {
  client: crate::helpers::http_client::HttpClient,
  settings: T,
  logger: crate::helpers::debug_logger::Logger,
}

impl<T: ProviderSettings> GenericAiProvider<T> {
  pub fn new(settings: T, logger: crate::helpers::debug_logger::Logger) -> Self {
    Self {
      client: crate::helpers::http_client::HttpClient::new(logger.clone()),
      settings,
      logger,
    }
  }

  pub async fn generate_text(&self, prompt: &str) -> Result<String, String> {
    self.logger.debug(&format!(
      "{} Service: Starting text generation with prompt length: {} characters",
      self.settings.provider_name(),
      prompt.len()
    ));

    let url = self.settings.url_template();
    let body = self.settings.body_builder(prompt);
    let headers = self.settings.headers();
    let path = self.settings.response_path();

    self.logger.debug(&format!(
      "{} Service: Sending request to API",
      self.settings.provider_name()
    ));

    let text = self
      .client
      .make_api_request(&url, body, headers, &path)
      .await?;

    self.logger.success(&format!(
      "{} Service: Successfully generated text of {} characters",
      self.settings.provider_name(),
      text.len()
    ));

    Ok(text)
  }
}

#[async_trait]
impl<T: ProviderSettings> crate::traits::ai::AiServiceTrait for GenericAiProvider<T> {
  async fn generate_text(&self, prompt: &str) -> Result<String, String> {
    self.generate_text(prompt).await
  }
}

impl<T: ProviderSettings> ProviderTrait for GenericAiProvider<T> {
  fn get_provider_name(&self) -> &'static str {
    self.settings.provider_name()
  }
}

pub struct OpenAiSettings {
  pub api_key: String,
}

impl ProviderSettings for OpenAiSettings {
  fn url_template(&self) -> String {
    "https://api.openai.com/v1/chat/completions".to_string()
  }

  fn body_builder(&self, prompt: &str) -> Value {
    serde_json::json!({
      "model": "gpt-3.5-turbo",
      "messages": [{"role": "user", "content": prompt}],
      "temperature": 0.7,
      "max_tokens": DEFAULT_MAX_TOKENS
    })
  }

  fn response_path(&self) -> Vec<&str> {
    vec!["choices", "0", "message", "content"]
  }

  fn headers(&self) -> HashMap<&str, String> {
    let mut h = HashMap::new();
    h.insert("Authorization", format!("Bearer {}", self.api_key));
    h.insert("Content-Type", "application/json".to_string());
    h
  }

  fn provider_name(&self) -> &'static str {
    "OpenAI"
  }
}

pub struct AnthropicSettings {
  pub api_key: String,
}

impl ProviderSettings for AnthropicSettings {
  fn url_template(&self) -> String {
    "https://api.anthropic.com/v1/messages".to_string()
  }

  fn body_builder(&self, prompt: &str) -> Value {
    serde_json::json!({
      "model": "claude-3-haiku-20240307",
      "max_tokens": DEFAULT_MAX_TOKENS,
      "temperature": 0.7,
      "messages": [{"role": "user", "content": prompt}]
    })
  }

  fn response_path(&self) -> Vec<&str> {
    vec!["content", "0", "text"]
  }

  fn headers(&self) -> HashMap<&str, String> {
    let mut h = HashMap::new();
    h.insert("x-api-key", self.api_key.clone());
    h.insert("anthropic-version", "2023-06-01".to_string());
    h
  }

  fn provider_name(&self) -> &'static str {
    "Anthropic"
  }
}

pub struct GrokSettings {
  pub api_key: String,
}

impl ProviderSettings for GrokSettings {
  fn url_template(&self) -> String {
    "https://api.x.ai/v1/chat/completions".to_string()
  }

  fn body_builder(&self, prompt: &str) -> Value {
    serde_json::json!({
      "model": "grok-beta",
      "messages": [{"role": "user", "content": prompt}],
      "temperature": 0.7,
      "max_tokens": DEFAULT_MAX_TOKENS
    })
  }

  fn response_path(&self) -> Vec<&str> {
    vec!["choices", "0", "message", "content"]
  }

  fn headers(&self) -> HashMap<&str, String> {
    let mut h = HashMap::new();
    h.insert("Authorization", format!("Bearer {}", self.api_key));
    h
  }

  fn provider_name(&self) -> &'static str {
    "Grok"
  }
}

pub struct DeepseekSettings {
  pub api_key: String,
}

impl ProviderSettings for DeepseekSettings {
  fn url_template(&self) -> String {
    "https://api.deepseek.com/v1/chat/completions".to_string()
  }

  fn body_builder(&self, prompt: &str) -> Value {
    serde_json::json!({
      "model": "deepseek-chat",
      "messages": [{"role": "user", "content": prompt}],
      "temperature": 0.7,
      "max_tokens": DEFAULT_MAX_TOKENS
    })
  }

  fn response_path(&self) -> Vec<&str> {
    vec!["choices", "0", "message", "content"]
  }

  fn headers(&self) -> HashMap<&str, String> {
    let mut h = HashMap::new();
    h.insert("Authorization", format!("Bearer {}", self.api_key));
    h
  }

  fn provider_name(&self) -> &'static str {
    "Deepseek"
  }
}

pub struct QwenSettings {
  pub api_key: String,
}

impl ProviderSettings for QwenSettings {
  fn url_template(&self) -> String {
    "https://dashscope.aliyuncs.com/api/v1/services/aigc/text-generation/generation".to_string()
  }

  fn body_builder(&self, prompt: &str) -> Value {
    serde_json::json!({
      "model": "qwen-turbo",
      "input": {"messages": [{"role": "user", "content": prompt}]},
      "parameters": {"temperature": 0.7, "max_tokens": DEFAULT_MAX_TOKENS}
    })
  }

  fn response_path(&self) -> Vec<&str> {
    vec!["output", "text"]
  }

  fn headers(&self) -> HashMap<&str, String> {
    let mut h = HashMap::new();
    h.insert("Authorization", format!("Bearer {}", self.api_key));
    h.insert("Content-Type", "application/json".to_string());
    h
  }

  fn provider_name(&self) -> &'static str {
    "Qwen"
  }
}

pub struct GoogleGeminiSettings {
  pub api_key: String,
}

impl ProviderSettings for GoogleGeminiSettings {
  fn url_template(&self) -> String {
    "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-flash:generateContent"
      .to_string()
  }

  fn body_builder(&self, prompt: &str) -> Value {
    serde_json::json!({
      "contents": [{"role": "user", "parts": [{"text": prompt}]}],
      "generationConfig": {"temperature": 0.7, "maxOutputTokens": DEFAULT_MAX_TOKENS}
    })
  }

  fn response_path(&self) -> Vec<&str> {
    vec!["candidates", "0", "content", "parts", "0", "text"]
  }

  fn headers(&self) -> HashMap<&str, String> {
    let mut h = HashMap::new();
    h.insert("Content-Type", "application/json".to_string());
    h
  }

  fn provider_name(&self) -> &'static str {
    "Google Gemini"
  }
}

pub struct LmStudioSettings {
  pub address: String,
}

impl ProviderSettings for LmStudioSettings {
  fn url_template(&self) -> String {
    format!("{}/v1/chat/completions", self.address.trim_end_matches('/'))
  }

  fn body_builder(&self, prompt: &str) -> Value {
    serde_json::json!({
      "model": "local-model",
      "messages": [{"role": "user", "content": prompt}],
      "temperature": 0.7,
      "max_tokens": DEFAULT_MAX_TOKENS
    })
  }

  fn response_path(&self) -> Vec<&str> {
    vec!["choices", "0", "message", "content"]
  }

  fn headers(&self) -> HashMap<&str, String> {
    let mut h = HashMap::new();
    h.insert("Content-Type", "application/json".to_string());
    h
  }

  fn provider_name(&self) -> &'static str {
    "LM Studio"
  }
}

pub struct OllamaSettings {
  pub address: String,
  pub model: String,
}

impl OllamaSettings {
  pub async fn get_available_models(
    &self,
    logger: crate::helpers::debug_logger::Logger,
  ) -> Result<Vec<String>, String> {
    let client = crate::helpers::http_client::HttpClient::new(logger);
    let url = format!("{}/api/tags", self.address.trim_end_matches('/'));
    let json_str = client.get(&url).await?;
    let json_response: Value = serde_json::from_str(&json_str)
      .map_err(|e| format!("Failed to parse JSON response: {}", e))?;
    let models: Vec<String> = json_response["models"]
      .as_array()
      .ok_or("Missing models array")?
      .iter()
      .map(|m| m["name"].as_str().unwrap_or("").to_string())
      .filter(|n| !n.is_empty())
      .collect();
    Ok(models)
  }
}

impl ProviderSettings for OllamaSettings {
  fn url_template(&self) -> String {
    format!("{}/api/generate", self.address.trim_end_matches('/'))
  }

  fn body_builder(&self, prompt: &str) -> Value {
    serde_json::json!({
      "model": self.model,
      "prompt": prompt,
      "stream": false
    })
  }

  fn response_path(&self) -> Vec<&str> {
    vec!["response"]
  }

  fn headers(&self) -> HashMap<&str, String> {
    let mut h = HashMap::new();
    h.insert("Content-Type", "application/json".to_string());
    h
  }

  fn provider_name(&self) -> &'static str {
    "Ollama"
  }
}
