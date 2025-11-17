/* sys lib */
use crate::AppState;
use tauri::State;

/* models */
use crate::models::response::Response;

/* helpers */
use crate::helpers::screenshot::{ScreenshotHelper, WindowInfo};

#[tauri::command]
#[allow(non_snake_case)]
pub async fn listWindows() -> Result<Response<Vec<WindowInfo>>, String> {
  match ScreenshotHelper::listWindows().await {
    Ok(windows) => Ok(Response::success(
      "Windows listed successfully".to_string(),
      windows,
    )),
    Err(e) => Ok(Response::new(
      crate::models::response::Status::Error,
      format!("Failed to list windows: {}", e),
      vec![],
    )),
  }
}

#[tauri::command]
#[allow(non_snake_case)]
pub async fn processVlmRequest(
  state: State<'_, AppState>,
  prompt: String,
  imageData: String,
) -> Result<Response<String>, String> {
  let mut vlmService = state.vlmService.lock().await;
  let result = vlmService.generateWithImage(&prompt, &imageData).await;
  Ok(result)
}

#[tauri::command]
#[allow(non_snake_case)]
pub async fn switchToVlmMode(
  state: State<'_, AppState>,
  windowId: Option<u32>,
  captureMode: Option<String>,
) -> Result<Response<()>, String> {
  {
    let voiceController = state.voiceController.lock().await;

    use crate::services::voice::CaptureMode;
    let mode = match captureMode.as_deref() {
      Some("window") => CaptureMode::SpecificWindow,
      _ => CaptureMode::EntireScreen,
    };

    voiceController.setVlmCaptureState(windowId, mode).await;

    voiceController.setVlmModeState().await;
  }

  Ok(Response::success(
    "VLM mode activated with capture settings".to_string(),
    (),
  ))
}
