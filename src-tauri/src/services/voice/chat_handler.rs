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

use super::VoiceState;

pub async fn process_chat_mode(
  text: &str,
  config: &VoiceConfig,
  state: &mut VoiceState,
  appHandle: &AppHandle,
  ttsService: &Arc<TokioMutex<TtsService>>,
  aiService: &Arc<TokioMutex<AiService>>,
  commandService: &Arc<TokioMutex<CommandService>>,
  _searchService: &Arc<TokioMutex<SearchService>>,
  listening: &Arc<AtomicBool>,
  logger: Logger,
) -> Result<(), String> {
  let loggerClone = logger.clone();

  let context = CommandExecutionContext {
    appHandle: appHandle.clone(),
    language: config.selectedLanguage.clone(),
    voiceInput: text.to_string(),
  };

  let (programmaticCommands, _) = commandService
    .lock()
    .await
    .findCommandsByPhrases(text, &context);

  for command in &programmaticCommands {
    super::programmatic_handler::execute_programmatic_command(
      command.clone(),
      state,
      appHandle,
      ttsService,
      commandService,
      listening,
      &context,
      &loggerClone,
    )
    .await?;
  }

  let _ = appHandle.emit(
    "ChatMessage",
    serde_json::json!({"type": "request", "text": text}),
  );

  let aiServiceClone = aiService.clone();
  let ttsServiceClone = ttsService.clone();
  let appHandleClone = appHandle.clone();
  let userQuery = text.to_string();

  tokio::spawn(async move {
    let mut aiLock = aiServiceClone.lock().await;
    let response = aiLock.generateText(&userQuery).await;

    if let Response {
      status: Status::Success,
      data,
      ..
    } = response
    {
      if let Some(textResponse) = data.as_str() {
        let _ = appHandleClone.emit(
          "ChatMessage",
          serde_json::json!({"type": "response", "text": textResponse}),
        );

        if super::VoiceEnabled.load(Ordering::SeqCst) {
          let cleanedText = CommonHelper::cleanMarkdownForTts(textResponse);
          let mut ttsLock = ttsServiceClone.lock().await;
          let _ = ttsLock.speak(&cleanedText, "text").await;
        }
      }
    }
  });

  Ok(())
}
