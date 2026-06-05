use nosql_orm::prelude::*;

use crate::entities::command_entity::CommandEntity;
use crate::entities::settings_entity::SettingsEntity;

pub struct BaseCrudService {
  json_provider: JsonProvider,
}

impl BaseCrudService {
  pub fn new(json_provider: JsonProvider) -> Self {
    Self { json_provider }
  }

  pub fn json_provider(&self) -> &JsonProvider {
    &self.json_provider
  }

  pub async fn get_settings(&self) -> Result<Option<SettingsEntity>, String> {
    let repo: Repository<SettingsEntity, _> = Repository::new(self.json_provider.clone());
    let all = repo.find_all().await.map_err(|e| e.to_string())?;
    Ok(all.into_iter().next())
  }

  pub async fn save_settings(&self, settings: SettingsEntity) -> Result<SettingsEntity, String> {
    let repo: Repository<SettingsEntity, _> = Repository::new(self.json_provider.clone());
    repo.save(settings).await.map_err(|e| e.to_string())
  }

  pub async fn get_commands(&self) -> Result<Vec<CommandEntity>, String> {
    let repo: Repository<CommandEntity, _> = Repository::new(self.json_provider.clone());
    repo.find_all().await.map_err(|e| e.to_string())
  }

  pub async fn save_commands(&self, commands: Vec<CommandEntity>) -> Result<(), String> {
    let repo: Repository<CommandEntity, _> = Repository::new(self.json_provider.clone());
    repo.delete_many(None).await.map_err(|e| e.to_string())?;
    for cmd in commands {
      repo.save(cmd).await.map_err(|e| e.to_string())?;
    }
    Ok(())
  }

  pub async fn get_command_by_id(&self, id: &str) -> Result<Option<CommandEntity>, String> {
    let repo: Repository<CommandEntity, _> = Repository::new(self.json_provider.clone());
    repo.find_by_id(id).await.map_err(|e| e.to_string())
  }

  pub async fn insert_command(&self, command: CommandEntity) -> Result<CommandEntity, String> {
    let repo: Repository<CommandEntity, _> = Repository::new(self.json_provider.clone());
    repo.save(command).await.map_err(|e| e.to_string())
  }

  pub async fn update_command(&self, command: CommandEntity) -> Result<CommandEntity, String> {
    let repo: Repository<CommandEntity, _> = Repository::new(self.json_provider.clone());
    repo.update(command).await.map_err(|e| e.to_string())
  }

  pub async fn delete_command(&self, id: &str) -> Result<bool, String> {
    let repo: Repository<CommandEntity, _> = Repository::new(self.json_provider.clone());
    repo.delete(id).await.map_err(|e| e.to_string())
  }
}
