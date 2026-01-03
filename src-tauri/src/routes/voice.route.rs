/* sys lib */
use crate::AppState;
use tauri::State;

/* models */
use crate::models::response::{Response, Status};

#[tauri::command]
#[allow(non_snake_case)]
pub async fn startVoiceRecognition(
  state: State<'_, AppState>,
  listenToAppAudio: Option<bool>,
  microphoneEnabled: Option<bool>,
) -> Result<Response, String> {
  let logger = state.logger.clone();
  let listenToAppAudio = listenToAppAudio.unwrap_or(false);
  let microphoneEnabled = microphoneEnabled.unwrap_or(true);

  logger.debug(&format!(
    "Route: Starting voice recognition - apps: {}, mic: {}",
    listenToAppAudio, microphoneEnabled
  ));

  let controller = state.voiceController.lock().await;
  let result = controller
    .startVoiceRecognition(listenToAppAudio, microphoneEnabled)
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
#[allow(non_snake_case)]
pub async fn startApplicationOnlyRecognition(
  state: State<'_, AppState>,
) -> Result<Response, String> {
  let logger = state.logger.clone();
  logger.debug("Route: Starting application-only voice recognition");

  let controller = state.voiceController.lock().await;
  let result = controller.startVoiceRecognition(true, false).await;

  if result.status == Status::Success {
    logger.success("Route: Application-only voice recognition started");
  } else {
    logger.error("Route: Failed to start application-only voice recognition");
  }

  Ok(result)
}

#[tauri::command]
#[allow(non_snake_case)]
pub async fn stopVoiceRecognition(state: State<'_, AppState>) -> Result<Response, String> {
  let logger = state.logger.clone();
  logger.debug("Route: Stopping voice recognition");

  let controller = state.voiceController.lock().await;
  let result = controller.stopVoiceRecognition().await;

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
