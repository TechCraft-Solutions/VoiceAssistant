use async_trait::async_trait;

use crate::models::command::{Command, TriggerPhrase};

use super::types::CommandValidator;

pub struct CommandValidatorImpl;

#[async_trait]
impl CommandValidator for CommandValidatorImpl {
  async fn validateCommand(&self, command: &Command) -> Result<(), Vec<String>> {
    let mut errors = Vec::new();

    if command.name.trim().is_empty() {
      errors.push("Command name cannot be empty".to_string());
    }

    if command.triggerPhrases.is_empty() {
      errors.push("Command must have at least one trigger phrase".to_string());
    }

    if command.target.trim().is_empty() {
      errors.push("Command target cannot be empty".to_string());
    }

    if command.commandType.trim().is_empty() {
      errors.push("Command type cannot be empty".to_string());
    }

    for phrase in &command.triggerPhrases {
      if let Err(phraseErrors) = self.validateTriggerPhrase(phrase).await {
        errors.push(format!(
          "Trigger phrase validation failed: {}",
          phraseErrors
        ));
      }
    }

    if errors.is_empty() {
      Ok(())
    } else {
      Err(errors)
    }
  }

  async fn validateTriggerPhrase(&self, phrase: &TriggerPhrase) -> Result<(), String> {
    if phrase.phrase.trim().is_empty() {
      return Err("Trigger phrase cannot be empty".to_string());
    }

    if phrase.phrase.len() < 2 {
      return Err("Trigger phrase must be at least 2 characters long".to_string());
    }

    Ok(())
  }
}
