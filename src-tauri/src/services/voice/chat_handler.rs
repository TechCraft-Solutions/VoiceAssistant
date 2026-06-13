use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::{AppHandle, Emitter};
use tokio::sync::Mutex as TokioMutex;

use crate::helpers::common::CommonHelper;
use crate::helpers::debug_logger::Logger;
use crate::models::response::{Response, Status};
use crate::models::voice_config::VoiceConfig;
use crate::services::ai::AiService;
use crate::services::command::{CommandExecutionContext, CommandService};
use crate::services::search::SearchService;
use crate::services::tts::TtsService;
use crate::services::voice_common::VoiceModeState;

use super::ProgrammaticCommands;

use super::VoiceState;

pub async fn process_chat_mode(
  text: &str,
  config: &VoiceConfig,
  state: &mut VoiceState,
  app_handle: &AppHandle,
  tts_service: &Arc<TokioMutex<TtsService>>,
  ai_service: &Arc<TokioMutex<AiService>>,
  command_service: &Arc<TokioMutex<CommandService>>,
  _search_service: &Arc<TokioMutex<SearchService>>,
  listening: &Arc<AtomicBool>,
  logger: Logger,
) -> Result<(), String> {
  let logger_clone = logger.clone();

  let context = CommandExecutionContext {
    app_handle: app_handle.clone(),
    language: config.selected_language.clone(),
    voice_input: text.to_string(),
  };

  let (programmatic_commands, _) = command_service
    .lock()
    .await
    .find_commands_by_phrases(text, &context);

  let mut voice_state: VoiceModeState = match state {
    VoiceState::Standby => VoiceModeState::Standby,
    VoiceState::WaitingCommand(_) => VoiceModeState::WaitingCommand,
    VoiceState::Chat => VoiceModeState::Chat,
  };

  for command in &programmatic_commands {
    ProgrammaticCommands::execute_voice_command(
      command,
      &mut voice_state,
      app_handle,
      tts_service,
      command_service,
      listening,
      &context,
      &logger_clone,
    )
    .await?;
  }

  *state = match voice_state {
    VoiceModeState::Standby => VoiceState::Standby,
    VoiceModeState::WaitingCommand => VoiceState::WaitingCommand(tokio::time::Instant::now()),
    VoiceModeState::Chat => VoiceState::Chat,
  };

  let _ = app_handle.emit(
    "ChatMessage",
    serde_json::json!({"type": "request", "text": text}),
  );

  let ai_service_clone = ai_service.clone();
  let tts_service_clone = tts_service.clone();
  let app_handle_clone = app_handle.clone();
  let logger_for_spawn = logger.clone();
  let user_query = text.to_string();

  tokio::spawn(async move {
    let mut ai_lock = ai_service_clone.lock().await;
    let response = ai_lock.generate_text(&user_query).await;

    if let Response {
      status: Status::Success,
      data,
      ..
    } = response
    {
      if let Some(text_response) = data.as_str() {
        let _ = app_handle_clone.emit(
          "ChatMessage",
          serde_json::json!({"type": "response", "text": text_response}),
        );

        if super::VoiceEnabled.load(Ordering::SeqCst) {
          let common_helper = CommonHelper::new(logger_for_spawn.clone());
          let cleaned_text = common_helper.clean_markdown_for_tts(text_response);
          let mut tts_lock = tts_service_clone.lock().await;
          let _ = tts_lock.speak(&cleaned_text, "text").await;
        }
      }
    }
  });

  Ok(())
}
