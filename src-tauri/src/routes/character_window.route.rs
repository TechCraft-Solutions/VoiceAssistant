/* sys lib */
use crate::AppState;
use tauri::State;

/* models */
use crate::models::response::{Response, Status};

#[tauri::command]
#[allow(non_snake_case)]
pub async fn createCharacterWindow(state: State<'_, AppState>) -> Result<Response, String> {
  let logger = state.logger.clone();
  logger.debug("Route: Creating character window");

  let controller = state.characterWindowController.lock().await;
  let result = controller.createCharacterWindow().await;

  if result.status == Status::Success {
    logger.success(&format!("Route: {}", result.message));
  } else {
    logger.error(&format!("Route: {}", result.message));
  }

  Ok(result)
}

#[tauri::command]
#[allow(non_snake_case)]
pub async fn closeCharacterWindow(state: State<'_, AppState>) -> Result<Response, String> {
  let logger = state.logger.clone();
  logger.debug("Route: Closing character window");

  let controller = state.characterWindowController.lock().await;
  let result = controller.closeCharacterWindow().await;

  if result.status == Status::Success {
    logger.success(&format!("Route: {}", result.message));
  } else {
    logger.error(&format!("Route: {}", result.message));
  }

  Ok(result)
}

#[tauri::command]
#[allow(non_snake_case)]
pub async fn getCharacterWindowPosition(
  state: State<'_, AppState>,
) -> Result<Response<(f64, f64)>, String> {
  let logger = state.logger.clone();
  logger.debug("Route: Getting character window position");

  let controller = state.characterWindowController.lock().await;
  let result = controller.getCharacterWindowPosition().await;

  if result.status == Status::Success {
    logger.success(&format!("Route: {}", result.message));
  } else {
    logger.error(&format!("Route: {}", result.message));
  }

  Ok(result)
}

#[tauri::command]
#[allow(non_snake_case)]
pub async fn setCharacterWindowPosition(
  state: State<'_, AppState>,
  x: f64,
  y: f64,
) -> Result<Response, String> {
  let logger = state.logger.clone();
  logger.debug(&format!(
    "Route: Setting character window position to ({}, {})",
    x, y
  ));

  let controller = state.characterWindowController.lock().await;
  let result = controller.setCharacterWindowPosition(x, y).await;

  if result.status == Status::Success {
    logger.success(&format!("Route: {}", result.message));
  } else {
    logger.error(&format!("Route: {}", result.message));
  }

  Ok(result)
}

#[tauri::command]
#[allow(non_snake_case)]
pub async fn showCharacterWindow(state: State<'_, AppState>) -> Result<Response, String> {
  let logger = state.logger.clone();
  logger.debug("Route: Showing character window");

  let controller = state.characterWindowController.lock().await;
  let result = controller.showCharacterWindow().await;

  if result.status == Status::Success {
    logger.success(&format!("Route: {}", result.message));
  } else {
    logger.error(&format!("Route: {}", result.message));
  }

  Ok(result)
}

#[tauri::command]
#[allow(non_snake_case)]
pub async fn hideCharacterWindow(state: State<'_, AppState>) -> Result<Response, String> {
  let logger = state.logger.clone();
  logger.debug("Route: Hiding character window");

  let controller = state.characterWindowController.lock().await;
  let result = controller.hideCharacterWindow().await;

  if result.status == Status::Success {
    logger.success(&format!("Route: {}", result.message));
  } else {
    logger.error(&format!("Route: {}", result.message));
  }

  Ok(result)
}

#[tauri::command]
#[allow(non_snake_case)]
pub async fn toggleCharacterWindow(state: State<'_, AppState>) -> Result<Response, String> {
  let logger = state.logger.clone();
  logger.debug("Route: Toggling character window");

  let controller = state.characterWindowController.lock().await;
  let result = controller.toggleCharacterWindow().await;

  if result.status == Status::Success {
    logger.success(&format!("Route: {}", result.message));
  } else {
    logger.error(&format!("Route: {}", result.message));
  }

  Ok(result)
}

#[tauri::command]
#[allow(non_snake_case)]
pub async fn setCharacterEmotion(
  state: State<'_, AppState>,
  emotion: String,
) -> Result<Response, String> {
  let logger = state.logger.clone();
  logger.debug(&format!(
    "Route: Setting character emotion to '{}'",
    emotion
  ));

  let controller = state.characterWindowController.lock().await;
  let result = controller.setCharacterEmotion(emotion).await;

  if result.status == Status::Success {
    logger.success(&format!("Route: {}", result.message));
  } else {
    logger.error(&format!("Route: {}", result.message));
  }

  Ok(result)
}

#[tauri::command]
#[allow(non_snake_case)]
pub async fn isCharacterWindowOpen(state: State<'_, AppState>) -> Result<bool, String> {
  let logger = state.logger.clone();
  logger.debug("Route: Checking if character window is open");

  let controller = state.characterWindowController.lock().await;
  let isOpen = controller.isCharacterWindowOpen().await;

  logger.debug(&format!("Route: Character window open status: {}", isOpen));

  Ok(isOpen)
}
