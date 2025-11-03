/* sys lib */
use crate::AppState;
use tauri::State;

/* models */
use crate::models::response::Response;

#[tauri::command]
#[allow(non_snake_case)]
pub async fn startVoiceRecognition(state: State<'_, AppState>) -> Result<Response, String> {
  let controller = state.voiceController.lock().await;
  Ok(controller.startVoiceRecognition().await)
}

#[tauri::command]
#[allow(non_snake_case)]
pub async fn stopVoiceRecognition(state: State<'_, AppState>) -> Result<Response, String> {
  let controller = state.voiceController.lock().await;
  Ok(controller.stopVoiceRecognition().await)
}
