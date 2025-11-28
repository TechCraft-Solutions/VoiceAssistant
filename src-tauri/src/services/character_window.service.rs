/* sys lib */
use std::sync::Mutex;
use tauri::{AppHandle, PhysicalPosition, PhysicalSize, WebviewWindow, WebviewWindowBuilder};

/* helpers */
use crate::helpers::debug_logger::Logger;

/* models */
use crate::models::response::{Response, Status};

/* character window specific imports */
use lazy_static::lazy_static;

lazy_static! {
  static ref CHARACTER_WINDOW: Mutex<Option<WebviewWindow>> = Mutex::new(None);
}

#[allow(non_snake_case)]
pub struct CharacterWindowService {
  appHandle: AppHandle,
  logger: Logger,
}

impl CharacterWindowService {
  #[allow(non_snake_case)]
  pub fn new(appHandle: AppHandle, logger: Logger) -> Self {
    Self { appHandle, logger }
  }

  #[allow(non_snake_case)]
  pub async fn createCharacterWindow(&self) -> Response {
    self
      .logger
      .debug("Service: Attempting to create character window");

    let mut window_guard = CHARACTER_WINDOW.lock().unwrap();

    if window_guard.is_some() {
      self.logger.warn("Service: Character window already exists");
      return Response::error("Character window already exists".to_string());
    }

    let screen_size = if let Ok(Some(monitor)) = self.appHandle.primary_monitor() {
      *monitor.size()
    } else {
      PhysicalSize::new(1920, 1080)
    };

    let x = (screen_size.width as f64 * 0.75).max(100.0);
    let y = (screen_size.height as f64 * 0.5).max(100.0);

    let window = match WebviewWindowBuilder::new(
      &self.appHandle,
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
    {
      Ok(window) => window,
      Err(e) => {
        self.logger.error(&format!(
          "Service: Failed to create character window: {}",
          e
        ));
        return Response::error(format!("Failed to create character window: {}", e));
      }
    };

    *window_guard = Some(window.clone());

    self
      .logger
      .success("Service: Character window created successfully");

    Response::success(
      "Character window created successfully".to_string(),
      serde_json::Value::Null,
    )
  }

  #[allow(non_snake_case)]
  pub async fn closeCharacterWindow(&self) -> Response {
    self
      .logger
      .debug("Service: Attempting to close character window");

    let mut window_guard = CHARACTER_WINDOW.lock().unwrap();

    if let Some(window) = window_guard.as_ref() {
      match window.close() {
        Ok(_) => {
          *window_guard = None;
          self
            .logger
            .success("Service: Character window closed successfully");
          Response::success(
            "Character window closed successfully".to_string(),
            serde_json::Value::Null,
          )
        }
        Err(e) => {
          self
            .logger
            .error(&format!("Service: Failed to close character window: {}", e));
          Response::error(format!("Failed to close character window: {}", e))
        }
      }
    } else {
      self
        .logger
        .warn("Service: No character window found to close");
      Response::error("Character window does not exist".to_string())
    }
  }

  #[allow(non_snake_case)]
  pub async fn getCharacterWindowPosition(&self) -> Response<(f64, f64)> {
    self
      .logger
      .debug("Service: Attempting to get character window position");

    let window_guard = CHARACTER_WINDOW.lock().unwrap();

    if let Some(window) = window_guard.as_ref() {
      match window.inner_position() {
        Ok(position) => {
          let result = (position.x as f64, position.y as f64);
          self.logger.debug(&format!(
            "Service: Character window position retrieved: ({}, {})",
            result.0, result.1
          ));
          Response::success(
            "Character window position retrieved successfully".to_string(),
            result,
          )
        }
        Err(e) => {
          self.logger.error(&format!(
            "Service: Failed to get character window position: {}",
            e
          ));
          Response::new(
            Status::Error,
            format!("Failed to get character window position: {}", e),
            (0.0, 0.0),
          )
        }
      }
    } else {
      self
        .logger
        .warn("Service: No character window found to get position");
      Response::new(
        Status::Error,
        "Character window does not exist".to_string(),
        (0.0, 0.0),
      )
    }
  }

  #[allow(non_snake_case)]
  pub async fn setCharacterWindowPosition(&self, x: f64, y: f64) -> Response {
    self.logger.debug(&format!(
      "Service: Attempting to set character window position to ({}, {})",
      x, y
    ));

    let window_guard = CHARACTER_WINDOW.lock().unwrap();

    if let Some(window) = window_guard.as_ref() {
      let position = PhysicalPosition::new(x, y);
      match window.set_position(position) {
        Ok(_) => {
          self.logger.success(&format!(
            "Service: Character window position updated to ({}, {})",
            x, y
          ));
          Response::success(
            "Character window position updated".to_string(),
            serde_json::Value::Null,
          )
        }
        Err(e) => {
          self.logger.error(&format!(
            "Service: Failed to set character window position: {}",
            e
          ));
          Response::error(format!("Failed to set character window position: {}", e))
        }
      }
    } else {
      self
        .logger
        .warn("Service: No character window found to set position");
      Response::error("Character window does not exist".to_string())
    }
  }

  #[allow(non_snake_case)]
  pub async fn showCharacterWindow(&self) -> Response {
    self
      .logger
      .debug("Service: Attempting to show character window");

    let window_guard = CHARACTER_WINDOW.lock().unwrap();

    if let Some(window) = window_guard.as_ref() {
      match window.show() {
        Ok(_) => {
          let _ = window.set_focus();
          self.logger.success("Service: Character window shown");
          Response::success(
            "Character window shown".to_string(),
            serde_json::Value::Null,
          )
        }
        Err(e) => {
          self
            .logger
            .error(&format!("Service: Failed to show character window: {}", e));
          Response::error(format!("Failed to show character window: {}", e))
        }
      }
    } else {
      self
        .logger
        .warn("Service: No character window found to show");
      Response::error("Character window does not exist".to_string())
    }
  }

  #[allow(non_snake_case)]
  pub async fn hideCharacterWindow(&self) -> Response {
    self
      .logger
      .debug("Service: Attempting to hide character window");

    let window_guard = CHARACTER_WINDOW.lock().unwrap();

    if let Some(window) = window_guard.as_ref() {
      match window.hide() {
        Ok(_) => {
          self.logger.success("Service: Character window hidden");
          Response::success(
            "Character window hidden".to_string(),
            serde_json::Value::Null,
          )
        }
        Err(e) => {
          self
            .logger
            .error(&format!("Service: Failed to hide character window: {}", e));
          Response::error(format!("Failed to hide character window: {}", e))
        }
      }
    } else {
      self
        .logger
        .warn("Service: No character window found to hide");
      Response::error("Character window does not exist".to_string())
    }
  }

  #[allow(non_snake_case)]
  pub async fn toggleCharacterWindow(&self) -> Response {
    self
      .logger
      .debug("Service: Attempting to toggle character window");

    let window_guard = CHARACTER_WINDOW.lock().unwrap();

    if let Some(window) = window_guard.as_ref() {
      match window.is_visible() {
        Ok(is_visible) => {
          let result = if is_visible {
            match window.hide() {
              Ok(_) => {
                self.logger.success("Service: Character window hidden");
                Response::success(
                  "Character window hidden".to_string(),
                  serde_json::Value::Null,
                )
              }
              Err(e) => {
                self
                  .logger
                  .error(&format!("Service: Failed to hide character window: {}", e));
                Response::error(format!("Failed to hide character window: {}", e))
              }
            }
          } else {
            match window.show() {
              Ok(_) => {
                let _ = window.set_focus();
                self.logger.success("Service: Character window shown");
                Response::success(
                  "Character window shown".to_string(),
                  serde_json::Value::Null,
                )
              }
              Err(e) => {
                self
                  .logger
                  .error(&format!("Service: Failed to show character window: {}", e));
                Response::error(format!("Failed to show character window: {}", e))
              }
            }
          };
          result
        }
        Err(e) => {
          self.logger.error(&format!(
            "Service: Failed to check character window visibility: {}",
            e
          ));
          Response::error(format!(
            "Failed to check character window visibility: {}",
            e
          ))
        }
      }
    } else {
      self
        .logger
        .warn("Service: No character window found to toggle");
      Response::error("Character window does not exist".to_string())
    }
  }

  #[allow(non_snake_case)]
  pub async fn setCharacterEmotion(&self, emotion: String) -> Response {
    self.logger.debug(&format!(
      "Service: Attempting to set character emotion to '{}'",
      emotion
    ));

    let window_guard = CHARACTER_WINDOW.lock().unwrap();

    if let Some(window) = window_guard.as_ref() {
      let script = format!(
        r#"if (window.setCharacterEmotion) {{
            window.setCharacterEmotion("{}");
        }}"#,
        emotion
      );

      match window.eval(&script) {
        Ok(_) => {
          self
            .logger
            .success(&format!("Service: Emotion '{}' set successfully", emotion));
          Response::success(
            format!("Emotion '{}' set successfully", emotion),
            serde_json::Value::Null,
          )
        }
        Err(e) => {
          self
            .logger
            .error(&format!("Service: Failed to execute emotion script: {}", e));
          Response::error(format!("Failed to execute emotion script: {}", e))
        }
      }
    } else {
      self
        .logger
        .warn("Service: No character window found to set emotion");
      Response::error("Character window does not exist".to_string())
    }
  }

  #[allow(non_snake_case)]
  pub async fn isCharacterWindowOpen(&self) -> bool {
    self
      .logger
      .debug("Service: Checking if character window is open");

    let window_guard = CHARACTER_WINDOW.lock().unwrap();
    let is_open = window_guard.is_some();

    self
      .logger
      .debug(&format!("Service: Character window is open: {}", is_open));

    is_open
  }
}
