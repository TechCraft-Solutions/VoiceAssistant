/* sys lib */
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use ts_rs::TS;

use crate::constants::{DEFAULT_API_PORT, OLLAMA_API_PORT};
use crate::helpers::debug_logger::Logger;

pub const DEFAULT_STT_MODEL_PATH: &str = "~/.vosk/models";
pub const DEFAULT_TTS_MODEL_PATH: &str = "~/.piper/models";

pub fn expand_path(path: &str, logger: &Logger) -> PathBuf {
  logger.debug(&format!("SettingsModel: Expanding path '{}'", path));
  let expanded = if path.starts_with("~/") {
    if let Ok(home) = std::env::var("HOME") {
      let result = path.replacen("~", &home, 1);
      logger.debug(&format!("SettingsModel: Expanded '~' to home '{}'", home));
      result
    } else {
      logger.warn("SettingsModel: Could not get HOME env var");
      path.to_string()
    }
  } else {
    path.to_string()
  };
  let result = PathBuf::from(expanded);
  logger.debug(&format!("SettingsModel: Expanded path is '{:?}'", result));
  result
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, TS)]
#[ts(rename_all = "snake_case")]
pub struct SettingsLocalModel {
  pub language: String,
  pub path: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, TS)]
#[ts(rename_all = "snake_case")]
pub struct SettingsModel {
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
  pub local_stt_models: Vec<SettingsLocalModel>,
  pub wake_word: String,
  pub listening_timeout_seconds: u64,
  pub listen_to_app_audio: bool,
  pub listening_mode: String,
  pub app_audio_whitelist: Vec<String>,
  pub character_window_enabled: bool,
  pub debug_window_enabled: bool,
  pub tauri_stt_use_device: String,
}

impl Default for SettingsModel {
  fn default() -> Self {
    Self {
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

impl SettingsModel {
  pub fn get_keys(&self) -> [&'static str; 26] {
    [
      "current_theme",
      "selected_ai",
      "selected_vlm",
      "selected_tts",
      "selected_stt",
      "selected_voice_language",
      "open_ai_api_key",
      "google_gemini_api_key",
      "anthropic_api_key",
      "grok_api_key",
      "deepseek_api_key",
      "qwen_api_key",
      "lm_studio_address",
      "vlm_lm_studio_address",
      "ollama_address",
      "selected_ollama_model",
      "local_tts_address",
      "local_stt_models",
      "wake_word",
      "listening_timeout_seconds",
      "listen_to_app_audio",
      "listening_mode",
      "app_audio_whitelist",
      "character_window_enabled",
      "debug_window_enabled",
      "tauri_stt_use_device",
    ]
  }
}
