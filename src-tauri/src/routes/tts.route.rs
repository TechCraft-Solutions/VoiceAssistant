/* sys lib */
use std::sync::Arc;
use tauri::{AppHandle, State};
use tokio::sync::Mutex;

/* controllers */
use crate::controllers::tts::TtsController;

/* models */
use crate::models::{response::Response, tts_config::TtsConfig};

/* services */
use crate::services::tts::TtsService;

#[tauri::command]
#[allow(non_snake_case)]
pub async fn saveTtsConfig(
  app: AppHandle,
  config: TtsConfig,
  ttsService: State<'_, Arc<Mutex<TtsService>>>,
) -> Result<Response, String> {
  Ok(TtsController::saveTtsConfig(app, config, ttsService).await)
}

#[tauri::command]
#[allow(non_snake_case)]
pub async fn loadTtsConfig(
  app: AppHandle,
  ttsService: State<'_, Arc<Mutex<TtsService>>>,
) -> Result<Response, String> {
  Ok(TtsController::loadTtsConfig(app, ttsService).await)
}

#[tauri::command]
#[allow(non_snake_case)]
pub async fn speakText(
  app: AppHandle,
  ttsService: State<'_, Arc<Mutex<TtsService>>>,
  text: String,
) -> Result<Response, String> {
  TtsController::speakText(app, ttsService, text).await
}
