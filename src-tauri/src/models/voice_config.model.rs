/* sys lib */
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::OnceLock;
use std::sync::{Arc, Mutex};

#[cfg(feature = "vosk")]
use vosk::Model;

#[cfg(feature = "vosk")]
static ModelCache: OnceLock<Mutex<HashMap<(Language, String), Arc<Model>>>> = OnceLock::new();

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

#[derive(Serialize, Deserialize, Clone)]
#[allow(non_snake_case)]
pub struct VoiceConfig {
  pub selectedSTT: STTType,
  pub selectedLanguage: Language,
  pub localModels: Vec<LocalModel>,
  pub wakeWord: String,
  pub listeningTimeoutSeconds: u64,
  pub appAudioWhitelist: Vec<String>,
  pub tauriSttUseDevice: Option<String>,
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
      tauriSttUseDevice: None,
    }
  }
}

#[allow(non_snake_case)]
impl VoiceConfig {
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
    self.tauriSttUseDevice = if settings.tauriSttUseDevice.is_empty() {
      None
    } else {
      Some(settings.tauriSttUseDevice.clone())
    };
  }

  pub fn getModelPath(&self, language: &Language) -> Option<String> {
    for model in &self.localModels {
      if &model.language == language {
        return Some(model.path.clone());
      }
    }
    None
  }

  #[cfg(feature = "vosk")]
  pub fn loadVoskModel(&self, language: &Language) -> Result<Arc<Model>, String> {
    let path = self
      .getModelPath(language)
      .ok_or_else(|| format!("No model path for language {:?}", language))?;

    let key = (language.clone(), path.clone());

    {
      let cache = ModelCache
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .unwrap();
      if let Some(model) = cache.get(&key) {
        return Ok(Arc::clone(model));
      }
    }

    Model::new(&path)
      .map(|model| {
        let modelArc = Arc::new(model);
        let mut cache = ModelCache
          .get_or_init(|| Mutex::new(HashMap::new()))
          .lock()
          .unwrap();
        cache.insert(key, Arc::clone(&modelArc));
        modelArc
      })
      .ok_or(format!("Failed to load vosk model from {}", path))
  }

  #[cfg(not(feature = "vosk"))]
  pub fn loadVoskModel(&self, language: &Language) -> Result<String, String> {
    println!("Vosk feature not available");
    Err("Vosk feature not available in this build".to_string())
  }
}
