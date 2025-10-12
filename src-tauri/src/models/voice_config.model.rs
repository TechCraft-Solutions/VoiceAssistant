/* sys lib */
use serde::{Deserialize, Serialize};
use std::sync::Arc;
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
  pub localModels: Vec<LocalModel>,
}

impl VoiceConfig {
  #[allow(non_snake_case)]
  pub fn modelExists(&self, language: &Language) -> bool {
    if let STTType::Local = self.selectedSTT {
      for model in &self.localModels {
        if &model.language == language {
          return std::fs::metadata(&model.path).is_ok();
        }
      }
      false
    } else {
      // For Gemini, assume always available or check API key separately
      matches!(self.selectedSTT, STTType::Gemini)
    }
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

  #[allow(non_snake_case)]
  pub fn loadModel(&self, language: &Language) -> Result<Arc<Model>, String> {
    if let Some(path) = self.getModelPath(language) {
      if let Some(model) = Model::new(&path) {
        Ok(Arc::new(model))
      } else {
        Err(format!("Failed to load model from: {}", path))
      }
    } else {
      Err(format!("No model path for language {:?}", language))
    }
  }
}
