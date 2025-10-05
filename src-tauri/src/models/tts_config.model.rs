/* sys lib */
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
#[allow(non_snake_case)]
pub struct CharacterAiConfig {
  pub userId: String,
  pub characterId: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[allow(non_snake_case)]
pub struct GoogleTtsConfig {
  pub apiKey: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[allow(non_snake_case)]
pub struct LocalTtsConfig {
  pub modelPath: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum TtsProvider {
  Google,
  Local,
  CharacterAi,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[allow(non_snake_case)]
pub struct TtsConfig {
  pub selectedProvider: TtsProvider,
  pub googleConfig: Option<GoogleTtsConfig>,
  pub localConfig: Option<LocalTtsConfig>,
  pub characterAiConfig: Option<CharacterAiConfig>,
}

impl Default for TtsConfig {
  fn default() -> Self {
    TtsConfig {
      selectedProvider: TtsProvider::Google,
      googleConfig: Some(GoogleTtsConfig {
        apiKey: String::new(),
      }),
      localConfig: Some(LocalTtsConfig {
        modelPath: "/usr/share/piper-voices/en/en_US/hfc_female/medium/en_US-hfc_female-medium.onnx".to_string(),
      }),
      characterAiConfig: Some(CharacterAiConfig {
        userId: String::new(),
        characterId: String::new(),
      }),
    }
  }
}
