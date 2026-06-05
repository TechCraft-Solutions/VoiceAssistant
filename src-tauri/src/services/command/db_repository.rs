use async_trait::async_trait;

use crate::entities::command_entity::CommandEntity;
use crate::models::command::Command;
use crate::services::base_crud_service::BaseCrudService;

use super::presets::getProgrammaticCommands;
use super::types::CommandRepository;

pub struct DbCommandRepository {
  base_crud_service: std::sync::Arc<BaseCrudService>,
}

#[async_trait]
impl CommandRepository for DbCommandRepository {
  async fn load_commands(&self) -> Result<Vec<Command>, String> {
    let entities = self.base_crud_service.get_commands().await?;

    let mut commands: Vec<Command> = entities
      .into_iter()
      .map(|e| Command {
        id: e.id.unwrap_or_default(),
        name: e.name,
        trigger_phrases: e
          .trigger_phrases
          .into_iter()
          .map(|tp| crate::models::command::TriggerPhrase {
            language: match tp.language.as_str() {
              "English" => crate::models::voice_config::Language::English,
              "Russian" => crate::models::voice_config::Language::Russian,
              _ => crate::models::voice_config::Language::English,
            },
            phrase: tp.phrase,
          })
          .collect(),
        target: e.target,
        command_type: e.command_type,
        is_programmatic: e.is_programmatic,
        enabled: e.enabled,
      })
      .collect();

    let programmatic_commands = getProgrammaticCommands();
    for progCmd in &programmatic_commands {
      let exists = commands.iter().any(|c| c.id == progCmd.id);
      if !exists {
        commands.push(progCmd.clone());
      }
    }

    Ok(commands)
  }

  async fn saveCommands(&self, commands: &[Command]) -> Result<(), String> {
    let entities: Vec<CommandEntity> = commands
      .iter()
      .map(|c| CommandEntity {
        id: Some(c.id.clone()),
        name: c.name.clone(),
        trigger_phrases: c
          .trigger_phrases
          .iter()
          .map(|tp| crate::entities::command_entity::TriggerPhraseEntity {
            language: match tp.language {
              crate::models::voice_config::Language::English => "English".to_string(),
              crate::models::voice_config::Language::Russian => "Russian".to_string(),
            },
            phrase: tp.phrase.clone(),
          })
          .collect(),
        target: c.target.clone(),
        command_type: c.command_type.clone(),
        is_programmatic: c.is_programmatic,
        enabled: c.enabled,
      })
      .collect();

    self.base_crud_service.save_commands(entities).await
  }
}

impl DbCommandRepository {
  pub fn new(base_crud_service: std::sync::Arc<BaseCrudService>) -> Self {
    Self {
      base_crud_service: base_crud_service,
    }
  }
}
