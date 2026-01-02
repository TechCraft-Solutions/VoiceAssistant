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
) -> Result<Response, String> {
  let logger = state.logger.clone();
  logger.debug(&format!(
    "Route: Starting voice recognition with audio mode: {}",
    if listenToAppAudio.is_some() {
      "microphone + application"
    } else {
      "microphone only"
    }
  ));

  let controller = state.voiceController.lock().await;
  let result = controller
    .startVoiceRecognition(listenToAppAudio.unwrap_or(false))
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
pub async fn getVoiceRecognitionState(state: State<'_, AppState>) -> Result<Response, String> {
  let logger = state.logger.clone();
  logger.debug("Route: Getting voice recognition state");

  let controller = state.voiceController.lock().await;
  let isListening = controller.isListening().await;

  logger.debug(&format!(
    "Route: Voice recognition state - listening: {}",
    isListening
  ));

  Ok(Response::success(
    "Retrieved voice recognition state".to_string(),
    serde_json::json!({"isListening": isListening}),
  ))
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
