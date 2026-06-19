use crate::AppState;
use tauri::Manager;

#[tauri::command]
pub async fn set_character_emotion(
  app_handle: tauri::AppHandle,
  emotion: String,
) -> Result<(), String> {
  let state = app_handle.state::<AppState>();
  let service = state.character_window_service.lock().await;
  let result = service.set_character_emotion(emotion).await;
  if result.status != crate::models::response::Status::Success {
    return Err(result.message);
  }
  Ok(())
}
