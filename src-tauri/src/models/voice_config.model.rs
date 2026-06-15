/* sys lib */
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[cfg(feature = "vosk")]
use std::collections::HashMap;
#[cfg(feature = "vosk")]
use std::sync::OnceLock;
#[cfg(feature = "vosk")]
use std::sync::{Arc, Mutex};
#[cfg(feature = "vosk")]
use vosk::Model;

#[cfg(feature = "vosk")]
use crate::errors::MutexResult;

#[cfg(feature = "vosk")]
static MODEL_CACHE: OnceLock<Mutex<HashMap<(Language, String), Arc<Model>>>> = OnceLock::new();

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq, Hash, TS, Default)]
pub enum Language {
  #[default]
  English,
  Russian,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(rename_all = "snake_case")]
pub enum STTType {
  Local,
  Gemini,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(rename_all = "snake_case")]
pub struct LocalModel {
  pub language: Language,
  pub path: String,
}

#[derive(Serialize, Deserialize, Clone, TS)]
#[ts(rename_all = "snake_case")]
pub struct VoiceConfig {
  pub selected_stt: STTType,
  pub selected_language: Language,
  pub local_models: Vec<LocalModel>,
  pub wake_word: String,
  pub listening_timeout_seconds: u64,
  pub app_audio_whitelist: Vec<String>,
  pub tauri_stt_use_device: Option<String>,
}

impl Default for VoiceConfig {
  fn default() -> Self {
    VoiceConfig {
      selected_stt: STTType::Local,
      selected_language: Language::English,
      local_models: vec![],
      wake_word: "ella".to_string(),
      listening_timeout_seconds: 30,
      app_audio_whitelist: vec![],
      tauri_stt_use_device: None,
    }
  }
}

impl VoiceConfig {
  pub fn set_from_settings(&mut self, settings: &crate::models::settings::SettingsModel) {
    self.selected_stt = match settings.selected_stt.as_str() {
      "Local STT" => STTType::Local,
      "Google STT" => STTType::Gemini,
      _ => STTType::Local,
    };

    if matches!(self.selected_stt, STTType::Gemini)
      && settings.google_gemini_api_key.trim().is_empty()
    {
      self.selected_stt = STTType::Local;
    }

    self.selected_language = match settings.selected_voice_language.as_str() {
      "English" => Language::English,
      "Russian" => Language::Russian,
      _ => Language::English,
    };

    self.local_models = settings
      .local_stt_models
      .iter()
      .map(|lm| LocalModel {
        language: match lm.language.as_str() {
          "English" => Language::English,
          "Russian" => Language::Russian,
          _ => Language::English,
        },
        path: lm.path.clone(),
      })
      .collect();

    self.wake_word = settings.wake_word.clone();
    self.listening_timeout_seconds = settings.listening_timeout_seconds;
    self.app_audio_whitelist = settings.app_audio_whitelist.clone();
    self.tauri_stt_use_device = if settings.tauri_stt_use_device.is_empty() {
      None
    } else {
      Some(settings.tauri_stt_use_device.clone())
    };
  }

  pub fn get_model_path(&self, language: &Language) -> Option<String> {
    for model in &self.local_models {
      if &model.language == language {
        return Some(model.path.clone());
      }
    }
    None
  }

  #[cfg(feature = "vosk")]
  pub fn load_vosk_model(&self, language: &Language) -> Result<Arc<Model>, String> {
    let path = self
      .get_model_path(language)
      .ok_or_else(|| format!("No model path for language {:?}", language))?;

    let key = (language.clone(), path.clone());

    {
      let cache = MODEL_CACHE
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock_result()?;
      if let Some(model) = cache.get(&key) {
        return Ok(Arc::clone(model));
      }
    }

    Model::new(&path)
      .map(|model| {
        let model_arc = Arc::new(model);
        let mut cache = match MODEL_CACHE
          .get_or_init(|| Mutex::new(HashMap::new()))
          .lock_result()
        {
          Ok(guard) => guard,
          Err(_) => return model_arc,
        };
        cache.insert(key, Arc::clone(&model_arc));
        model_arc
      })
      .ok_or(format!("Failed to load vosk model from {}", path))
  }

  #[cfg(not(feature = "vosk"))]
  pub fn load_vosk_model(&self, _language: &Language) -> Result<String, String> {
    Err("Vosk feature not available in this build".to_string())
  }
}
