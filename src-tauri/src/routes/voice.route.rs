/* sys lib */
use crate::AppState;
use tauri::State;

/* models */
use crate::models::response::{Response, Status};

#[tauri::command]
pub async fn start_voice_recognition(
  state: State<'_, AppState>,
  listen_to_app_audio: Option<bool>,
  microphone_enabled: Option<bool>,
) -> Result<Response, String> {
  let logger = state.logger.clone();
  let listen_to_app_audio = listen_to_app_audio.unwrap_or(false);
  let microphone_enabled = microphone_enabled.unwrap_or(true);

  logger.debug(&format!(
    "Route: Starting voice recognition - apps: {}, mic: {}",
    listen_to_app_audio, microphone_enabled
  ));

  let mut service = state.voice_state.service.lock().await;
  let result = service
    .start_recognition(listen_to_app_audio, microphone_enabled)
    .await;

  if result.status == Status::Success {
    logger.success(&format!(
      "Route: Voice recognition started - {}",
      result.message
    ));
  } else {
    logger.error(&format!(
      "Route: Failed to start voice recognition - {}",
      result.message
    ));
  }

  Ok(result)
}

#[tauri::command]
pub async fn start_application_only_recognition(
  state: State<'_, AppState>,
) -> Result<Response, String> {
  let logger = state.logger.clone();
  logger.debug("Route: Starting application-only voice recognition");

  let mut service = state.voice_state.service.lock().await;
  let result = service.start_recognition(true, false).await;

  if result.status == Status::Success {
    logger.success("Route: Application-only voice recognition started");
  } else {
    logger.error("Route: Failed to start application-only voice recognition");
  }

  Ok(result)
}

#[tauri::command]
pub async fn stop_voice_recognition(state: State<'_, AppState>) -> Result<Response, String> {
  let logger = state.logger.clone();
  logger.debug("Route: Stopping voice recognition");

  let mut service = state.voice_state.service.lock().await;
  let result = service.stop_recognition().await;

  if result.status == Status::Success {
    logger.success(&format!(
      "Route: Voice recognition stopped - {}",
      result.message
    ));
  } else {
    logger.error(&format!(
      "Route: Failed to stop voice recognition - {}",
      result.message
    ));
  }

  Ok(result)
}

#[tauri::command]
pub async fn get_voice_recognition_state(state: State<'_, AppState>) -> Result<Response, String> {
  let service = state.voice_state.service.lock().await;
  let is_listening = service.is_listening();

  Ok(Response {
    status: Status::Success,
    message: "Voice recognition state retrieved".to_string(),
    data: serde_json::json!({ "is_listening": is_listening }),
  })
}
