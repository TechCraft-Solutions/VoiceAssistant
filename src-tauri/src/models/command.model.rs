/* sys lib */
use super::voice_config::Language;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
#[allow(non_snake_case)]
pub struct TriggerPhrase {
  pub language: Language,
  pub phrase: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[allow(non_snake_case)]
pub struct Command {
  pub id: String,
  pub name: String,
  pub triggerPhrases: Vec<TriggerPhrase>,
  pub target: String,
  pub commandType: String,
  pub isProgrammatic: bool,
  #[serde(default = "defaultEnabled")]
  pub enabled: bool,
}

#[allow(non_snake_case)]
fn defaultEnabled() -> bool {
  true
}
