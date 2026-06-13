/* sys lib */
use crate::AppState;
use tauri::State;

/* models */
use crate::models::response::{Response, Status};

/* helpers */
use crate::helpers::window::{WindowHelper, WindowInfo};

/* services */
use crate::services::vlm_voice::CaptureMode;

#[tauri::command]
pub async fn list_windows(state: State<'_, AppState>) -> Result<Response<Vec<WindowInfo>>, String> {
  let logger = state.logger.clone();
  logger.debug("Route: Starting to list windows");

  match WindowHelper::list_windows().await {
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
pub async fn process_vlm_request(
  state: State<'_, AppState>,
  prompt: String,
  image_data: String,
) -> Result<Response<String>, String> {
  let logger = state.logger.clone();
  logger.debug(&format!(
    "Route: Processing VLM request with prompt length: {} characters",
    prompt.len()
  ));

  let mut vlm_service = state.vlm_state.service.lock().await;
  let result = vlm_service.generate_with_image(&prompt, &image_data).await;

  if result.status == Status::Success {
    logger.success("Route: VLM request processed successfully");
  } else {
    logger.error(&format!("Route: VLM request failed - {}", result.message));
  }

  Ok(result)
}

#[tauri::command]
pub async fn start_vlm_recognition(
  state: State<'_, AppState>,
  window_id: Option<u32>,
  capture_mode: Option<String>,
) -> Result<Response<serde_json::Value>, String> {
  let logger = state.logger.clone();
  logger.debug(&format!(
    "Route: Starting VLM voice recognition with window_id: {:?}, capture_mode: {:?}",
    window_id, capture_mode
  ));

  let capture_mode_result = match capture_mode.as_deref() {
    Some("window") => CaptureMode::SpecificWindow,
    _ => CaptureMode::EntireScreen,
  };

  {
    let vlm_voice_service = state.vlm_state.vlm_voice_service.lock().await;
    vlm_voice_service
      .set_vlm_capture_state(window_id, capture_mode_result)
      .await;
  }

  let mut vlm_voice_service = state.vlm_state.vlm_voice_service.lock().await;
  let result = vlm_voice_service.start_recognition().await;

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
pub async fn stop_vlm_recognition(
  state: State<'_, AppState>,
) -> Result<Response<serde_json::Value>, String> {
  let logger = state.logger.clone();
  logger.debug("Route: Stopping VLM voice recognition");

  let mut vlm_voice_service = state.vlm_state.vlm_voice_service.lock().await;
  let result = vlm_voice_service.stop_recognition().await;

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
