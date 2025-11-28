/* sys lib */
use crate::AppState;
use tauri::State;

/* models */
use crate::models::response::{Response, Status};

#[tauri::command]
#[allow(non_snake_case)]
pub async fn createDebugWindow(state: State<'_, AppState>) -> Result<Response, String> {
  let logger = state.logger.clone();
  logger.debug("Route: Creating debug window");

  let controller = state.debugWindowController.lock().await;
  let result = controller.createDebugWindow().await;

  if result.status == Status::Success {
    logger.success(&format!("Route: {}", result.message));
  } else {
    logger.error(&format!("Route: {}", result.message));
  }

  Ok(result)
}

#[tauri::command]
#[allow(non_snake_case)]
pub async fn closeDebugWindow(state: State<'_, AppState>) -> Result<Response, String> {
  let logger = state.logger.clone();
  logger.debug("Route: Closing debug window");

  let controller = state.debugWindowController.lock().await;
  let result = controller.closeDebugWindow().await;

  if result.status == Status::Success {
    logger.success(&format!("Route: {}", result.message));
  } else {
    logger.error(&format!("Route: {}", result.message));
  }

  Ok(result)
}

#[tauri::command]
#[allow(non_snake_case)]
pub async fn toggleDebugWindow(state: State<'_, AppState>) -> Result<Response, String> {
  let logger = state.logger.clone();
  logger.debug("Route: Toggling debug window");

  let controller = state.debugWindowController.lock().await;
  let result = controller.toggleDebugWindow().await;

  if result.status == Status::Success {
    logger.success(&format!("Route: {}", result.message));
  } else {
    logger.error(&format!("Route: {}", result.message));
  }

  Ok(result)
}

#[tauri::command]
#[allow(non_snake_case)]
pub async fn isDebugWindowOpen(state: State<'_, AppState>) -> Result<bool, String> {
  let logger = state.logger.clone();
  logger.debug("Route: Checking if debug window is open");

  let controller = state.debugWindowController.lock().await;
  let isOpen = controller.isDebugWindowOpen().await;

  logger.debug(&format!("Route: Debug window open status: {}", isOpen));

  Ok(isOpen)
}
