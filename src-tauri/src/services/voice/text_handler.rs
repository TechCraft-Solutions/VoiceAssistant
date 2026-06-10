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
use crate::services::voice_common::VoiceCommon;

pub async fn handle_recognized_text(
  text: &str,
  config: &VoiceConfig,
  state: &mut VoiceState,
  app_handle: &AppHandle,
  tts_service: &Arc<TokioMutex<TtsService>>,
  ai_service: &Arc<TokioMutex<AiService>>,
  command_service: &Arc<TokioMutex<CommandService>>,
  search_service: &Arc<TokioMutex<SearchService>>,
  listening: &Arc<AtomicBool>,
  logger: Logger,
) -> Result<(), String> {
  let _text_lower = VoiceCommon::normalize_text(text);

  match state {
    VoiceState::Standby => {
      if VoiceCommon::check_wake_word(text, config) {
        *state = VoiceState::WaitingCommand(Instant::now());
        let ready_audio_files = [
          "ready_commands.wav",
          "can_help.wav",
          "your_service.wav",
          "yes_sir.wav",
          "affirmative.wav",
        ];
        let random_audio = super::service::VoiceService::getRandomAudioFile(&ready_audio_files);
        if let Err(e) = tts_service
          .lock()
          .await
          .play_audio_file(&random_audio)
          .await
        {
          logger.error(&format!(
            "Failed to play ready audio file '{}': {}",
            random_audio, e
          ));
          *state = VoiceState::Standby;
          return Err(e);
        }

        let command_part = VoiceCommon::extract_command_after_wake_word(text, config);
        if !command_part.is_empty() {
          super::command_handler::process_command_mode(
            &command_part,
            config,
            state,
            app_handle,
            tts_service,
            command_service,
            search_service,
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
        app_handle,
        tts_service,
        command_service,
        search_service,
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
        app_handle,
        tts_service,
        ai_service,
        command_service,
        search_service,
        listening,
        logger.clone(),
      )
      .await?;
    }
  }

  Ok(())
}
