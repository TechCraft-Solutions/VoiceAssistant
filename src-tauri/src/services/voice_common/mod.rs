use crate::models::voice_config::VoiceConfig;

pub struct VoiceCommon;

impl VoiceCommon {
  pub fn extract_command_after_wake_word(text: &str, config: &VoiceConfig) -> String {
    let text_lower = text.to_lowercase();
    let wake_word_lower = config.wake_word.to_lowercase();

    let mut command_part = text_lower.clone();
    if let Some(pos) = command_part.find(&wake_word_lower) {
      command_part = command_part[pos + wake_word_lower.len()..]
        .trim()
        .to_string();
    }
    command_part
  }

  pub fn check_wake_word(text: &str, config: &VoiceConfig) -> bool {
    text
      .to_lowercase()
      .contains(&config.wake_word.to_lowercase())
  }

  pub fn normalize_text(text: &str) -> String {
    text.to_lowercase()
  }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum VoiceModeState {
  Standby,
  WaitingCommand,
  Chat,
}
