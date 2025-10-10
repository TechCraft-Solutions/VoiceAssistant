/* sys lib */
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tauri::{AppHandle, Manager};
use vosk::Model;

#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash)]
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
pub struct VoiceConfig {
  pub selectedLanguage: Language,
  pub englishModelPath: String,
  pub russianModelPath: String,
}

impl VoiceConfig {
  #[allow(non_snake_case)]
  pub fn new(app: &AppHandle) -> Self {
    let documentDir = app
      .path()
      .document_dir()
      .expect("Failed to get documents directory");
    let voskModelsDir = documentDir.join("vosk_models");

    VoiceConfig {
      selectedLanguage: Language::English,
      englishModelPath: voskModelsDir
        .join("vosk-model-small-en-us-0.15")
        .to_string_lossy()
        .to_string(),
      russianModelPath: voskModelsDir
        .join("vosk-model-small-ru-0.22")
        .to_string_lossy()
        .to_string(),
    }
  }

  #[allow(non_snake_case)]
  pub fn loadModel(&self, language: Language) -> Result<Arc<Model>, String> {
    match language {
      Language::English => {
        if let Some(model) = Model::new(&self.englishModelPath) {
          Ok(Arc::new(model))
        } else {
          Err(format!(
            "Failed to load English model from: {}",
            self.englishModelPath
          ))
        }
      }
      Language::Russian => {
        if let Some(model) = Model::new(&self.russianModelPath) {
          Ok(Arc::new(model))
        } else {
          Err(format!(
            "Failed to load Russian model from: {}",
            self.russianModelPath
          ))
        }
      }
    }
  }
}
