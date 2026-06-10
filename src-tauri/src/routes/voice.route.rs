/* sys lib */
use crate::AppState;
use tauri::State;

/* models */
use crate::models::response::{Response, Status};

#[tauri::command]
pub async fn start_voice_recognition(
  state: State<'_, AppState>,
  listen_to_app_audio: Option<bool>,
  microphoneEnabled: Option<bool>,
) -> Result<Response, String> {
  let logger = state.logger.clone();
  let listen_to_app_audio = listen_to_app_audio.unwrap_or(false);
  let microphoneEnabled = microphoneEnabled.unwrap_or(true);

  logger.debug(&format!(
    "Route: Starting voice recognition - apps: {}, mic: {}",
    listen_to_app_audio, microphoneEnabled
  ));

  let controller = state.voice_state.controller.lock().await;
  let result = controller
    .start_voice_recognition(listen_to_app_audio, microphoneEnabled)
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

  let controller = state.voice_state.controller.lock().await;
  let result = controller.start_voice_recognition(true, false).await;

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

  let controller = state.voice_state.controller.lock().await;
  let result = controller.stop_voice_recognition().await;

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
  let controller = state.voice_state.controller.lock().await;
  let is_listening = controller.is_listening().await;

  Ok(Response {
    status: Status::Success,
    message: "Voice recognition state retrieved".to_string(),
    data: serde_json::json!({ "is_listening": is_listening }),
  })
}
