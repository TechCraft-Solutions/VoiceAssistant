/* sys lib */
use crate::AppState;
use tauri::State;

/* models */
use crate::models::response::{Response, Status};

/* helpers */
use crate::helpers::window_helper::{WindowHelper, WindowInfo};

/* services */
use crate::services::vlm_voice::CaptureMode;

#[tauri::command]
#[allow(non_snake_case)]
pub async fn listWindows(state: State<'_, AppState>) -> Result<Response<Vec<WindowInfo>>, String> {
  let logger = state.logger.clone();
  logger.debug("Route: Starting to list windows");

  match WindowHelper::listWindows().await {
    Ok(windows) => {
      logger.success(&format!(
        "Route: Successfully listed {} windows",
        windows.len()
      ));
      Ok(Response::success(
        "Windows listed successfully".to_string(),
        windows,
      ))
    }
    Err(e) => {
      logger.error(&format!("Route: Failed to list windows: {}", e));
      Ok(Response::new(
        Status::Error,
        format!("Failed to list windows: {}", e),
        vec![],
      ))
    }
  }
}

#[tauri::command]
#[allow(non_snake_case)]
pub async fn processVlmRequest(
  state: State<'_, AppState>,
  prompt: String,
  imageData: String,
) -> Result<Response<String>, String> {
  let logger = state.logger.clone();
  logger.debug(&format!(
    "Route: Processing VLM request with prompt length: {} characters",
    prompt.len()
  ));

  let mut vlmService = state.vlmService.lock().await;
  let result = vlmService.generateWithImage(&prompt, &imageData).await;

  if result.status == Status::Success {
    logger.success("Route: VLM request processed successfully");
  } else {
    logger.error(&format!("Route: VLM request failed - {}", result.message));
  }

  Ok(result)
}

#[tauri::command]
#[allow(non_snake_case)]
pub async fn switchToVlmMode(
  state: State<'_, AppState>,
  windowId: Option<u32>,
  captureMode: Option<String>,
) -> Result<Response<()>, String> {
  let logger = state.logger.clone();
  logger.debug(&format!(
    "Route: Switching to VLM mode with windowId: {:?}, captureMode: {:?}",
    windowId, captureMode
  ));

  let captureModeResult = match captureMode.as_deref() {
    Some("window") => CaptureMode::SpecificWindow,
    _ => CaptureMode::EntireScreen,
  };

  {
    let vlmController = state.vlmController.lock().await;
    let _ = vlmController
      .setVlmCaptureState(windowId, captureModeResult)
      .await;
    let _ = vlmController.setVlmModeState().await;
  }

  logger.success(&format!(
    "Route: VLM mode activated with capture settings - windowId: {:?}, mode: {:?}",
    windowId, captureMode
  ));
  Ok(Response::success(
    "VLM mode activated with capture settings".to_string(),
    (),
  ))
}

#[tauri::command]
#[allow(non_snake_case)]
pub async fn startVlmRecognition(
  state: State<'_, AppState>,
) -> Result<Response<serde_json::Value>, String> {
  let logger = state.logger.clone();
  logger.debug("Route: Starting VLM voice recognition");

  let vlmController = state.vlmController.lock().await;
  let result = vlmController.startVlmRecognition().await;

  match result.status {
    Status::Success => {
      logger.success("Route: VLM voice recognition started successfully");
    }
    _ => {
      logger.error(&format!(
        "Route: Failed to start VLM voice recognition - {}",
        result.message
      ));
    }
  }

  Ok(result)
}

#[tauri::command]
#[allow(non_snake_case)]
pub async fn stopVlmRecognition(
  state: State<'_, AppState>,
) -> Result<Response<serde_json::Value>, String> {
  let logger = state.logger.clone();
  logger.debug("Route: Stopping VLM voice recognition");

  let vlmController = state.vlmController.lock().await;
  let result = vlmController.stopVlmRecognition().await;

  match result.status {
    Status::Success => {
      logger.success("Route: VLM voice recognition stopped successfully");
    }
    _ => {
      logger.error(&format!(
        "Route: Failed to stop VLM voice recognition - {}",
        result.message
      ));
    }
  }

  Ok(result)
}

#[tauri::command]
#[allow(non_snake_case)]
pub async fn handleVlmRecognizedText(
  state: State<'_, AppState>,
  text: String,
) -> Result<Response<serde_json::Value>, String> {
  let logger = state.logger.clone();
  logger.debug(&format!("Route: Handling VLM recognized text - '{}'", text));

  let vlmController = state.vlmController.lock().await;
  let result = vlmController.handleRecognizedText(&text).await;

  match result.status {
    Status::Success => {
      logger.success("Route: VLM recognized text handled successfully");
    }
    _ => {
      logger.error(&format!(
        "Route: Failed to handle VLM recognized text - {}",
        result.message
      ));
    }
  }

  Ok(result)
}
