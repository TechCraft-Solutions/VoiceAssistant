/* sys lib */
use super::voice_config::Language;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[allow(non_snake_case)]
#[ts(rename_all = "snake_case")]
pub struct TriggerPhrase {
  pub language: Language,
  pub phrase: String,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(rename_all = "snake_case")]
pub struct Command {
  pub id: String,
  pub name: String,
  pub trigger_phrases: Vec<TriggerPhrase>,
  pub target: String,
  pub command_type: String,
  pub is_programmatic: bool,
  #[serde(default = "default_enabled")]
  pub enabled: bool,
}

fn default_enabled() -> bool {
  true
}

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(rename_all = "snake_case")]
pub struct TriggerPhraseTemplate {
  pub language: Language,
  pub phrase_template: String,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(rename_all = "snake_case")]
pub struct PlaceholderDefinition {
  pub name: String,
  pub display_name: String,
  pub description: String,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(rename_all = "snake_case")]
pub struct PlatformTarget {
  pub windows: String,
  pub linux: String,
  pub macos: String,
  pub android: Option<String>,
  pub ios: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(rename_all = "snake_case")]
pub struct CommandTemplate {
  pub id: String,
  pub name: String,
  pub description: String,
  pub command_type: String,
  pub platform_target: PlatformTarget,
  pub trigger_phrases: Vec<TriggerPhraseTemplate>,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(rename_all = "snake_case")]
pub struct CommandTemplateExtended {
  pub template: CommandTemplate,
  pub placeholders: Vec<PlaceholderDefinition>,
  pub is_programmatic: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(rename_all = "snake_case")]
pub struct PlatformInfo {
  pub os: String,
  pub is_mobile: bool,
}
