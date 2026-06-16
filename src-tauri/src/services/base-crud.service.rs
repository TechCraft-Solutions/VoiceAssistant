use nosql_orm::prelude::*;

use crate::entities::command_entity::CommandEntity;
use crate::entities::settings_entity::SettingsEntity;
use crate::helpers::debug_logger::Logger;

pub struct BaseCrudService {
  json_provider: JsonProvider,
  logger: Logger,
}

impl BaseCrudService {
  pub fn new(json_provider: JsonProvider, logger: Logger) -> Self {
    Self {
      json_provider,
      logger,
    }
  }

  pub async fn get_settings(&self) -> Result<Option<SettingsEntity>, String> {
    self.logger.debug("BaseCrudService: Getting settings");
    let repo: Repository<SettingsEntity, _> = Repository::new(self.json_provider.clone());
    let result = repo.find_all().await.map_err(|e| e.to_string())?;
    self
      .logger
      .debug(&format!("BaseCrudService: Got {} settings", result.len()));
    Ok(result.into_iter().next())
  }

  pub async fn save_settings(&self, settings: SettingsEntity) -> Result<SettingsEntity, String> {
    self.logger.debug("BaseCrudService: Saving settings");
    let repo: Repository<SettingsEntity, _> = Repository::new(self.json_provider.clone());
    repo.save(settings).await.map_err(|e| {
      self
        .logger
        .error(&format!("BaseCrudService: Failed to save settings: {}", e));
      e.to_string()
    })
  }

  pub async fn get_commands(&self) -> Result<Vec<CommandEntity>, String> {
    self.logger.debug("BaseCrudService: Getting commands");
    let repo: Repository<CommandEntity, _> = Repository::new(self.json_provider.clone());
    repo.find_all().await.map_err(|e| {
      self
        .logger
        .error(&format!("BaseCrudService: Failed to get commands: {}", e));
      e.to_string()
    })
  }

  pub async fn save_commands(&self, commands: Vec<CommandEntity>) -> Result<(), String> {
    self.logger.debug(&format!(
      "BaseCrudService: Saving {} commands",
      commands.len()
    ));
    let repo: Repository<CommandEntity, _> = Repository::new(self.json_provider.clone());
    repo.delete_many(None).await.map_err(|e| e.to_string())?;
    for cmd in commands {
      repo.save(cmd).await.map_err(|e| {
        self
          .logger
          .error(&format!("BaseCrudService: Failed to save command: {}", e));
        e.to_string()
      })?;
    }
    self
      .logger
      .debug("BaseCrudService: Commands saved successfully");
    Ok(())
  }
}
