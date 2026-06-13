use nosql_orm::Model;
use nosql_orm::Validate;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::constants::{DEFAULT_API_PORT, OLLAMA_API_PORT};

#[derive(Debug, Clone, Serialize, Deserialize, Model, Validate, TS)]
#[table_name("settings")]
#[serde(rename_all = "snake_case")]
pub struct SettingsEntity {
  pub id: Option<String>,

  pub current_theme: String,

  pub selected_ai: String,

  pub selected_vlm: String,

  pub selected_tts: String,

  pub selected_stt: String,

  pub selected_voice_language: String,

  pub open_ai_api_key: String,

  pub google_gemini_api_key: String,

  pub anthropic_api_key: String,

  pub grok_api_key: String,

  pub deepseek_api_key: String,

  pub qwen_api_key: String,

  pub lm_studio_address: String,

  pub vlm_lm_studio_address: String,

  pub ollama_address: String,

  pub selected_ollama_model: String,

  pub local_tts_address: String,

  pub local_stt_models: Vec<LocalSttModel>,

  pub wake_word: String,

  pub listening_timeout_seconds: u64,

  pub listen_to_app_audio: bool,

  pub listening_mode: String,

  pub app_audio_whitelist: Vec<String>,

  pub character_window_enabled: bool,

  pub debug_window_enabled: bool,

  pub tauri_stt_use_device: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct LocalSttModel {
  pub language: String,
  pub path: String,
}

impl Default for SettingsEntity {
  fn default() -> Self {
    Self {
      id: None,
      current_theme: "light".to_string(),
      selected_ai: "Google Gemini".to_string(),
      selected_vlm: "Google Gemini".to_string(),
      selected_tts: "Google TTS".to_string(),
      selected_stt: "Local STT".to_string(),
      selected_voice_language: "English".to_string(),
      open_ai_api_key: "".to_string(),
      google_gemini_api_key: "".to_string(),
      anthropic_api_key: "".to_string(),
      grok_api_key: "".to_string(),
      deepseek_api_key: "".to_string(),
      qwen_api_key: "".to_string(),
      lm_studio_address: format!("http://127.0.0.1:{}", DEFAULT_API_PORT),
      vlm_lm_studio_address: format!("http://127.0.0.1:{}", DEFAULT_API_PORT),
      ollama_address: format!("http://127.0.0.1:{}", OLLAMA_API_PORT),
      selected_ollama_model: "llama2".to_string(),
      local_tts_address: "".to_string(),
      local_stt_models: vec![],
      wake_word: "ella".to_string(),
      listening_timeout_seconds: 30,
      listen_to_app_audio: false,
      listening_mode: "microphone".to_string(),
      app_audio_whitelist: vec![],
      character_window_enabled: false,
      debug_window_enabled: false,
      tauri_stt_use_device: "".to_string(),
    }
  }
}

impl From<SettingsEntity> for crate::models::settings::SettingsModel {
  fn from(entity: SettingsEntity) -> Self {
    Self {
      current_theme: entity.current_theme,
      selected_ai: entity.selected_ai,
      selected_vlm: entity.selected_vlm,
      selected_tts: entity.selected_tts,
      selected_stt: entity.selected_stt,
      selected_voice_language: entity.selected_voice_language,
      open_ai_api_key: entity.open_ai_api_key,
      google_gemini_api_key: entity.google_gemini_api_key,
      anthropic_api_key: entity.anthropic_api_key,
      grok_api_key: entity.grok_api_key,
      deepseek_api_key: entity.deepseek_api_key,
      qwen_api_key: entity.qwen_api_key,
      lm_studio_address: entity.lm_studio_address,
      vlm_lm_studio_address: entity.vlm_lm_studio_address,
      ollama_address: entity.ollama_address,
      selected_ollama_model: entity.selected_ollama_model,
      local_tts_address: entity.local_tts_address,
      local_stt_models: entity
        .local_stt_models
        .into_iter()
        .map(|lm| crate::models::settings::SettingsLocalModel {
          language: lm.language,
          path: lm.path,
        })
        .collect(),
      wake_word: entity.wake_word,
      listening_timeout_seconds: entity.listening_timeout_seconds,
      listen_to_app_audio: entity.listen_to_app_audio,
      listening_mode: entity.listening_mode,
      app_audio_whitelist: entity.app_audio_whitelist,
      character_window_enabled: entity.character_window_enabled,
      debug_window_enabled: entity.debug_window_enabled,
      tauri_stt_use_device: entity.tauri_stt_use_device,
    }
  }
}

impl From<crate::models::settings::SettingsModel> for SettingsEntity {
  fn from(model: crate::models::settings::SettingsModel) -> Self {
    Self {
      id: None,
      current_theme: model.current_theme,
      selected_ai: model.selected_ai,
      selected_vlm: model.selected_vlm,
      selected_tts: model.selected_tts,
      selected_stt: model.selected_stt,
      selected_voice_language: model.selected_voice_language,
      open_ai_api_key: model.open_ai_api_key,
      google_gemini_api_key: model.google_gemini_api_key,
      anthropic_api_key: model.anthropic_api_key,
      grok_api_key: model.grok_api_key,
      deepseek_api_key: model.deepseek_api_key,
      qwen_api_key: model.qwen_api_key,
      lm_studio_address: model.lm_studio_address,
      vlm_lm_studio_address: model.vlm_lm_studio_address,
      ollama_address: model.ollama_address,
      selected_ollama_model: model.selected_ollama_model,
      local_tts_address: model.local_tts_address,
      local_stt_models: model
        .local_stt_models
        .into_iter()
        .map(|lm| LocalSttModel {
          language: lm.language,
          path: lm.path,
        })
        .collect(),
      wake_word: model.wake_word,
      listening_timeout_seconds: model.listening_timeout_seconds,
      listen_to_app_audio: model.listen_to_app_audio,
      listening_mode: model.listening_mode,
      app_audio_whitelist: model.app_audio_whitelist,
      character_window_enabled: model.character_window_enabled,
      debug_window_enabled: model.debug_window_enabled,
      tauri_stt_use_device: model.tauri_stt_use_device,
    }
  }
}
