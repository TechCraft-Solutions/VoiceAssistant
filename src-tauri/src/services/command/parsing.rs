use crate::errors::MutexResult;
use crate::helpers::phrase_matching::PhraseMatcher;
use crate::models::command::Command;
use crate::services::command::types::CommandExecutionContext;

use super::service::CommandService;

impl CommandService {
  pub fn find_commands_by_phrases(
    &self,
    voice_input: &str,
    context: &CommandExecutionContext,
  ) -> (Vec<Command>, Vec<Command>) {
    let commands = match self.commands_cache.lock_result() {
      Ok(guard) => guard,
      Err(_) => return (Vec::new(), Vec::new()),
    };
    let mut programmatic_commands = Vec::new();
    let mut regular_commands = Vec::new();
    let voice_lower = voice_input.to_lowercase();

    for command in commands.iter() {
      if !command.enabled {
        continue;
      }

      for phrase in &command.trigger_phrases {
        if phrase.language == context.language
          && PhraseMatcher::matches_phrase_optimized(&phrase.phrase, &voice_lower, &self.logger)
        {
          let mut command_clone = command.clone();
          if let Some(message) =
            PhraseMatcher::extract_message(&phrase.phrase, &voice_lower, &self.logger)
          {
            command_clone.target = command_clone.target.replace("${message}", &message);
          }

          if command.is_programmatic {
            programmatic_commands.push(command_clone);
          } else {
            regular_commands.push(command_clone);
          }
          break;
        }
      }
    }

    (programmatic_commands, regular_commands)
  }
}
