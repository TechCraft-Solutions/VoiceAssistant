use nosql_orm::Model;
use nosql_orm::Validate;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, Deserialize, Model, Validate, TS)]
#[table_name("commands")]
#[serde(rename_all = "snake_case")]
pub struct CommandEntity {
  pub id: Option<String>,

  pub name: String,

  pub trigger_phrases: Vec<TriggerPhraseEntity>,

  pub target: String,

  pub command_type: String,

  pub is_programmatic: bool,

  pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct TriggerPhraseEntity {
  pub language: String,
  pub phrase: String,
}

impl Default for CommandEntity {
  fn default() -> Self {
    Self {
      id: None,
      name: String::new(),
      trigger_phrases: vec![],
      target: String::new(),
      command_type: String::new(),
      is_programmatic: false,
      enabled: true,
    }
  }
}
