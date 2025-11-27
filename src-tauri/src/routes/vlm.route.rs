/* sys lib */
use crate::AppState;
use tauri::State;

/* models */
use crate::models::response::Response;

/* helpers */
use crate::helpers::window_helper::{WindowHelper, WindowInfo};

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
        crate::models::response::Status::Error,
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

  if result.status == crate::models::response::Status::Success {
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

  {
    let voiceController = state.voiceController.lock().await;

    use crate::services::voice::CaptureMode;
    let mode = match captureMode.as_deref() {
      Some("window") => {
        logger.debug("Route: Setting capture mode to SpecificWindow");
        CaptureMode::SpecificWindow
      }
      _ => {
        logger.debug("Route: Setting capture mode to EntireScreen");
        CaptureMode::EntireScreen
      }
    };

    voiceController.setVlmCaptureState(windowId, mode).await;
    voiceController.setVlmModeState().await;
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
