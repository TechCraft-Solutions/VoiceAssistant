/* sys lib */
use crate::AppState;
use tauri::{AppHandle, State};

/* models */
use crate::models::response::Response;

#[tauri::command]
#[allow(non_snake_case)]
pub async fn speakText(
  app: AppHandle,
  state: State<'_, AppState>,
  text: String,
) -> Result<Response, String> {
  let controller = state.ttsController.lock().await;
  Ok(controller.speakText(app, text).await)
}
