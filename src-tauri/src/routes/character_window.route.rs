/* sys lib */
use lazy_static::lazy_static;
use std::sync::Mutex;
use tauri::{AppHandle, WebviewWindowBuilder};

lazy_static! {
  static ref CHARACTER_WINDOW: Mutex<Option<tauri::WebviewWindow>> = Mutex::new(None);
}

#[tauri::command]
#[allow(non_snake_case)]
pub async fn createCharacterWindow(app: AppHandle) -> Result<String, String> {
  let mut windowGuard = CHARACTER_WINDOW.lock().unwrap();

  if windowGuard.is_some() {
    return Ok("Character window already exists".to_string());
  }

  let screen_size = if let Ok(Some(monitor)) = app.primary_monitor() {
    *monitor.size()
  } else {
    tauri::PhysicalSize::new(1920, 1080)
  };

  let x = (screen_size.width as f64 * 0.75).max(100.0);
  let y = (screen_size.height as f64 * 0.5).max(100.0);

  let window = WebviewWindowBuilder::new(
    &app,
    "character",
    tauri::WebviewUrl::App("character.html".into()),
  )
  .title("Character Window")
  .decorations(false)
  .transparent(true)
  .always_on_top(true)
  .visible(true)
  .focused(false)
  .resizable(false)
  .skip_taskbar(true)
  .inner_size(450.0, 600.0)
  .position(x, y)
  .build()
  .map_err(|e| format!("Failed to create character window: {}", e))?;

  *windowGuard = Some(window);
  Ok("Character window created successfully".to_string())
}

#[tauri::command]
#[allow(non_snake_case)]
pub async fn closeCharacterWindow() -> Result<String, String> {
  let mut windowGuard = CHARACTER_WINDOW.lock().unwrap();

  if let Some(window) = windowGuard.as_ref() {
    window.close().map_err(|e| e.to_string())?;
    *windowGuard = None;
    Ok("Character window closed".to_string())
  } else {
    Err("Character window does not exist".to_string())
  }
}

#[tauri::command]
#[allow(non_snake_case)]
pub async fn getCharacterWindowPosition() -> Result<(f64, f64), String> {
  let windowGuard = CHARACTER_WINDOW.lock().unwrap();

  if let Some(window) = windowGuard.as_ref() {
    let position = window
      .inner_position()
      .map_err(|e| format!("Failed to get window position: {}", e))?;
    Ok((position.x as f64, position.y as f64))
  } else {
    Err("Character window does not exist".to_string())
  }
}

#[tauri::command]
#[allow(non_snake_case)]
pub async fn setCharacterWindowPosition(x: f64, y: f64) -> Result<String, String> {
  let windowGuard = CHARACTER_WINDOW.lock().unwrap();

  if let Some(window) = windowGuard.as_ref() {
    let position = tauri::PhysicalPosition::new(x, y);
    window
      .set_position(position)
      .map_err(|e| format!("Failed to set window position: {}", e))?;
    Ok("Character window position updated".to_string())
  } else {
    Err("Character window does not exist".to_string())
  }
}

#[tauri::command]
#[allow(non_snake_case)]
pub async fn showCharacterWindow() -> Result<String, String> {
  let windowGuard = CHARACTER_WINDOW.lock().unwrap();

  if let Some(window) = windowGuard.as_ref() {
    window.show().map_err(|e| e.to_string())?;
    window.set_focus().ok();
    Ok("Character window shown".to_string())
  } else {
    Err("Character window does not exist".to_string())
  }
}

#[tauri::command]
#[allow(non_snake_case)]
pub async fn hideCharacterWindow() -> Result<String, String> {
  let windowGuard = CHARACTER_WINDOW.lock().unwrap();

  if let Some(window) = windowGuard.as_ref() {
    window.hide().map_err(|e| e.to_string())?;
    Ok("Character window hidden".to_string())
  } else {
    Err("Character window does not exist".to_string())
  }
}

#[tauri::command]
#[allow(non_snake_case)]
pub async fn toggleCharacterWindow() -> Result<String, String> {
  let windowGuard = CHARACTER_WINDOW.lock().unwrap();

  if let Some(window) = windowGuard.as_ref() {
    if window.is_visible().unwrap_or(false) {
      window.hide().map_err(|e| e.to_string())?;
      Ok("Character window hidden".to_string())
    } else {
      window.show().map_err(|e| e.to_string())?;
      window.set_focus().ok();
      Ok("Character window shown".to_string())
    }
  } else {
    Err("Character window does not exist".to_string())
  }
}

#[tauri::command]
#[allow(non_snake_case)]
pub async fn setCharacterEmotion(emotion: String) -> Result<String, String> {
  let windowGuard = CHARACTER_WINDOW.lock().unwrap();

  if let Some(window) = windowGuard.as_ref() {
    let script = format!(
      r#"if (window.setCharacterEmotion) {{
          window.setCharacterEmotion("{}");
      }}"#,
      emotion
    );

    window
      .eval(&script)
      .map_err(|e| format!("Failed to execute emotion script: {}", e))?;

    Ok(format!("Emotion '{}' set successfully", emotion))
  } else {
    Err("Character window does not exist".to_string())
  }
}
