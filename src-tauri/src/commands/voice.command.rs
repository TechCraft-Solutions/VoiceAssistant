use crate::AppState;
use tauri::State;

use crate::models::response::Response;

#[tauri::command]
pub async fn start_voice_recognition(
  state: State<'_, AppState>,
  listen_to_app_audio: Option<bool>,
  microphone_enabled: Option<bool>,
) -> Result<Response, String> {
  let listen_to_app_audio = listen_to_app_audio.unwrap_or(false);
  let microphone_enabled = microphone_enabled.unwrap_or(true);

  let mut service = state.voice_state.service.lock().await;
  Ok(
    service
      .start_recognition(listen_to_app_audio, microphone_enabled)
      .await,
  )
}

#[tauri::command]
pub async fn start_application_only_recognition(
  state: State<'_, AppState>,
) -> Result<Response, String> {
  let mut service = state.voice_state.service.lock().await;
  Ok(service.start_recognition(true, false).await)
}

#[tauri::command]
pub async fn stop_voice_recognition(state: State<'_, AppState>) -> Result<Response, String> {
  let mut service = state.voice_state.service.lock().await;
  Ok(service.stop_recognition().await)
}

#[tauri::command]
pub async fn get_voice_recognition_state(state: State<'_, AppState>) -> Result<Response, String> {
  let service = state.voice_state.service.lock().await;
  let is_listening = service.is_listening();

  Ok(Response::success(
    "Voice recognition state retrieved".to_string(),
    serde_json::json!({ "is_listening": is_listening }),
  ))
}
