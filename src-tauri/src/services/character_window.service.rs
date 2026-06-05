/* sys lib */
use crate::AppState;
#[cfg(desktop)]
use tauri::WebviewWindow;
#[cfg(desktop)]
use tauri::WebviewWindowBuilder;
use tauri::{AppHandle, Emitter, Manager};

/* helpers */
use crate::helpers::debug_logger::Logger;

/* models */
use crate::models::response::{Response, Status};

pub struct CharacterWindowService {
  app_handle: AppHandle,
  logger: Logger,
}

impl CharacterWindowService {
  pub fn new(app_handle: AppHandle, logger: Logger) -> Self {
    Self { app_handle, logger }
  }

  #[cfg(desktop)]
  pub async fn create_character_window(&self) -> Response {
    self
      .logger
      .debug("[CHAR_WINDOW] create_character_window() called");
    self
      .logger
      .debug("Service: Attempting to create character window");

    self
      .logger
      .debug("[CHAR_WINDOW] Checking if character window already exists...");
    if self.app_handle.get_webview_window("character").is_some() {
      self.logger.warn("Service: Character window already exists");
      return Response::error("Character window already exists".to_string());
    }
    self
      .logger
      .debug("[CHAR_WINDOW] No existing character window, proceeding to build");

    self
      .logger
      .debug("[CHAR_WINDOW] Calling build_character_window()...");
    match self.build_character_window().await {
      Ok(_) => {
        self
          .logger
          .success("Service: Character window created successfully");
        self
          .logger
          .info("[CHAR_WINDOW] build_character_window succeeded");
        Response::success(
          "Character window created successfully".to_string(),
          serde_json::Value::Null,
        )
      }
      Err(e) => {
        self.logger.error(&format!(
          "Service: Failed to create character window: {}",
          e
        ));
        self.logger.error(&format!(
          "[CHAR_WINDOW] build_character_window failed with error: {}",
          e
        ));
        Response::error(format!("Failed to create character window: {}", e))
      }
    }
  }

  #[cfg(mobile)]
  pub async fn create_character_window(&self) -> Response {
    self
      .logger
      .debug("Service: Character window enabled on mobile - emitting state change");

    let _ = self.app_handle.emit("character-window-state-changed", true);

    Response::success(
      "Character window state updated on mobile".to_string(),
      serde_json::Value::Null,
    )
  }

  #[cfg(desktop)]
  async fn build_character_window(&self) -> Result<(), Box<dyn std::error::Error>> {
    self
      .logger
      .info("[CHAR_WINDOW] build_character_window: Starting...");
    self
      .logger
      .info("[CHAR_WINDOW] build_character_window: Creating WebviewWindowBuilder...");
    let character_window = WebviewWindowBuilder::new(
      &self.app_handle,
      "character",
      tauri::WebviewUrl::App("/character".into()),
    )
    .build()?;
    self.logger.info("[CHAR_WINDOW] build_character_window: WebviewWindowBuilder created, about to call build()...");

    self
      .logger
      .debug("[CHAR_WINDOW] build_character_window: build() succeeded, setting title...");
    character_window.set_title("Character Window")?;
    self
      .logger
      .info("[CHAR_WINDOW] build_character_window: Title set to 'Character Window'");

    self
      .logger
      .debug("[CHAR_WINDOW] build_character_window: Getting AppState to update subwindows...");
    let app_state: tauri::State<'_, AppState> = self.app_handle.state();
    let mut subwindows = app_state.character_window.lock().await;
    subwindows.insert("character".to_string());
    self
      .logger
      .info("[CHAR_WINDOW] build_character_window: Added 'character' to subwindows set");

    self.setup_character_window_close_handler(character_window.clone());
    self
      .logger
      .info("[CHAR_WINDOW] build_character_window: Close handler setup complete");

    self
      .logger
      .debug("[CHAR_WINDOW] build_character_window: Loading settings for theme...");
    let settings_controller = app_state.settings_controller.lock().await;
    let settings_response = settings_controller.load_settings().await;
    if settings_response.status == Status::Success {
      self.logger.debug(&format!(
        "Character window created with theme: {}",
        settings_response.data.current_theme
      ));
    } else {
      self
        .logger
        .warn("[CHAR_WINDOW] build_character_window: Failed to load settings");
    }

    self
      .logger
      .info("[CHAR_WINDOW] build_character_window: Complete, returning Ok(())");
    Ok(())
  }

  #[cfg(desktop)]
  fn setup_character_window_close_handler(&self, character_window: WebviewWindow) {
    let app_handle_clone = self.app_handle.clone();
    let logger_clone = self.logger.clone();

    character_window.on_window_event(move |event| {
      if let tauri::WindowEvent::CloseRequested { .. } = event {
        let app_handle_clone = app_handle_clone.clone();
        let logger_clone = logger_clone.clone();

        tauri::async_runtime::spawn(async move {
          let app_state: tauri::State<'_, AppState> = app_handle_clone.state();
          let mut character_window = app_state.character_window.lock().await;
          character_window.remove("character");

          let settings_controller = app_state.settings_controller.lock().await;
          let settings_response = settings_controller.load_settings().await;

          if settings_response.status == Status::Success {
            let mut settings = settings_response.data;
            settings.character_window_enabled = false;

            let save_result = settings_controller.save_settings(settings.clone()).await;

            if save_result.status == Status::Success {
              logger_clone.info("Service: Character window closed - settings updated");
              let _ = app_handle_clone.emit("character-window-state-changed", false);
            } else {
              logger_clone.error("Service: Character window closed - failed to update settings");
            }
          }
        });
      }
    });
  }

  #[cfg(desktop)]
  pub async fn close_character_window(&self) -> Response {
    self
      .logger
      .debug("Service: Attempting to close character window");

    if let Some(character_window) = self.app_handle.get_webview_window("character") {
      match character_window.destroy() {
        Ok(_) => {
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
      Response::error("No character window found".to_string())
    }
  }

  #[cfg(mobile)]
  pub async fn close_character_window(&self) -> Response {
    self
      .logger
      .debug("Service: Character window disabled on mobile - emitting state change");

    let _ = self
      .app_handle
      .emit("character-window-state-changed", false);

    Response::success(
      "Character window state updated on mobile".to_string(),
      serde_json::Value::Null,
    )
  }

  pub async fn set_character_emotion(&self, emotion: String) -> Response {
    #[cfg(desktop)]
    {
      self.logger.debug(&format!(
        "Service: Attempting to set character emotion to '{}'",
        emotion
      ));

      if let Some(character_window) = self.app_handle.get_webview_window("character") {
        let script = format!(
          r#"
          if (window.setCharacterEmotion) {{
            window.setCharacterEmotion("{}");
          }}"#,
          emotion
        );

        match character_window.eval(&script) {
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
        Response::error("No character window found".to_string())
      }
    }

    #[cfg(mobile)]
    {
      self.logger.debug(&format!(
        "Service: Character emotion '{}' ignored on mobile - no window",
        emotion
      ));
      Response::success(
        format!("Emotion '{}' ignored on mobile", emotion),
        serde_json::Value::Null,
      )
    }
  }
}
