/* sys lib */
use crate::AppState;
use tauri::State;

/* models */
use crate::models::response::Response;

/* helpers */
use crate::helpers::screenshot::ScreenshotHelper;

#[tauri::command]
#[allow(non_snake_case)]
pub async fn captureScreen() -> Result<Response<String>, String> {
  match ScreenshotHelper::captureScreen().await {
    Ok(base64Image) => Ok(Response::success(
      "Screen captured successfully".to_string(),
      base64Image,
    )),
    Err(e) => Ok(Response::new(
      crate::models::response::Status::Error,
      format!("Failed to capture screen: {}", e),
      format!("Failed to capture screen: {}", e),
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
pub async fn switchToVlmMode() -> Result<Response<()>, String> {
  Ok(Response::success("VLM mode activated".to_string(), ()))
}
