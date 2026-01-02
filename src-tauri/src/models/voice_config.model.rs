/* sys lib */
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[cfg(feature = "vosk")]
use vosk::Model;

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq, Hash)]
pub enum Language {
  English,
  Russian,
}

impl Default for Language {
  fn default() -> Self {
    Language::English
  }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[allow(non_snake_case)]
pub enum STTType {
  Local,
  Gemini,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[allow(non_snake_case)]
pub struct LocalModel {
  pub language: Language,
  pub path: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[allow(non_snake_case)]
pub struct VoiceConfig {
  pub selectedSTT: STTType,
  pub selectedLanguage: Language,
  pub localModels: Vec<LocalModel>,
  pub wakeWord: String,
  pub listeningTimeoutSeconds: u64,
  pub appAudioWhitelist: Vec<String>,
}

impl Default for VoiceConfig {
  fn default() -> Self {
    VoiceConfig {
      selectedSTT: STTType::Local,
      selectedLanguage: Language::English,
      localModels: vec![],
      wakeWord: "ella".to_string(),
      listeningTimeoutSeconds: 30,
      appAudioWhitelist: vec![],
    }
  }
}

impl VoiceConfig {
  #[allow(non_snake_case)]
  pub fn setFromSettings(&mut self, settings: &crate::models::settings::SettingsModel) {
    self.selectedSTT = match settings.selectedSTT.as_str() {
      "Local STT" => STTType::Local,
      "Google STT" => STTType::Gemini,
      _ => STTType::Local,
    };

    if matches!(self.selectedSTT, STTType::Gemini) && settings.googleGeminiApiKey.trim().is_empty()
    {
      self.selectedSTT = STTType::Local;
    }

    self.selectedLanguage = match settings.selectedVoiceLanguage.as_str() {
      "English" => Language::English,
      "Russian" => Language::Russian,
      _ => Language::English,
    };

    self.localModels = settings
      .localSttModels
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

    self.wakeWord = settings.wakeWord.clone();
    self.listeningTimeoutSeconds = settings.listeningTimeoutSeconds;
    self.appAudioWhitelist = settings.appAudioWhitelist.clone();
  }

  #[allow(non_snake_case)]
  pub fn getModelPath(&self, language: &Language) -> Option<String> {
    for model in &self.localModels {
      if &model.language == language {
        return Some(model.path.clone());
      }
    }
    None
  }

  #[cfg(feature = "vosk")]
  #[allow(non_snake_case)]
  pub fn loadVoskModel(&self, language: &Language) -> Result<Arc<Model>, String> {
    if let Some(path) = self.getModelPath(language) {
      Model::new(&path)
        .map(|model| Arc::new(model))
        .ok_or_else(|| format!("Failed to load vosk model from {}", path))
    } else {
      Err(format!("No model path for language {:?}", language))
    }
  }

  #[cfg(not(feature = "vosk"))]
  #[allow(non_snake_case)]
  pub fn loadVoskModel(&self, language: &Language) -> Result<String, String> {
    println!("Vosk feature not available");
    Err("Vosk feature not available in this build".to_string())
  }
}
