use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use tauri::AppHandle;
use tokio::sync::Mutex as TokioMutex;
use tokio::time::Instant;

use crate::helpers::debug_logger::Logger;
use crate::models::voice_config::VoiceConfig;
use crate::services::ai::AiService;
use crate::services::command::CommandService;
use crate::services::search::SearchService;
use crate::services::tts::TtsService;

use super::VoiceState;

pub async fn handle_recognized_text(
  text: &str,
  config: &VoiceConfig,
  state: &mut VoiceState,
  appHandle: &AppHandle,
  ttsService: &Arc<TokioMutex<TtsService>>,
  aiService: &Arc<TokioMutex<AiService>>,
  commandService: &Arc<TokioMutex<CommandService>>,
  searchService: &Arc<TokioMutex<SearchService>>,
  listening: &Arc<AtomicBool>,
  logger: Logger,
) -> Result<(), String> {
  let textLower = text.to_lowercase();

  match state {
    VoiceState::Standby => {
      if textLower.contains(&config.wakeWord.to_lowercase()) {
        *state = VoiceState::WaitingCommand(Instant::now());
        let readyAudioFiles = [
          "ready_commands.wav",
          "can_help.wav",
          "your_service.wav",
          "yes_sir.wav",
          "affirmative.wav",
        ];
        let randomAudio = super::service::VoiceService::getRandomAudioFile(&readyAudioFiles);
        ttsService.lock().await.playAudioFile(&randomAudio).await?;

        let wakeLower = config.wakeWord.to_lowercase();
        let mut commandPart = textLower.clone();
        if let Some(pos) = commandPart.find(&wakeLower) {
          commandPart = commandPart[pos + wakeLower.len()..].trim().to_string();
        }
        if !commandPart.is_empty() {
          super::command_handler::process_command_mode(
            &commandPart,
            config,
            state,
            appHandle,
            ttsService,
            commandService,
            searchService,
            listening,
            logger.clone(),
          )
          .await?;
        }
      }
    }
    VoiceState::WaitingCommand(_) => {
      super::command_handler::process_command_mode(
        text,
        config,
        state,
        appHandle,
        ttsService,
        commandService,
        searchService,
        listening,
        logger.clone(),
      )
      .await?;
    }
    VoiceState::Chat => {
      super::chat_handler::process_chat_mode(
        text,
        config,
        state,
        appHandle,
        ttsService,
        aiService,
        commandService,
        searchService,
        listening,
        logger.clone(),
      )
      .await?;
    }
  }

  Ok(())
}
