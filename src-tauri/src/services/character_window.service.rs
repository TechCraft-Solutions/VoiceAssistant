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

  #[cfg(desktop)]
  #[allow(non_snake_case)]
  pub async fn createCharacterWindow(&self) -> Response {
    self
      .logger
      .debug("Service: Attempting to create character window");

    if self.appHandle.get_webview_window("character").is_some() {
      self.logger.warn("Service: Character window already exists");
      return Response::error("Character window already exists".to_string());
    }

    match self.buildCharacterWindow().await {
      Ok(_) => {
        self
          .logger
          .success("Service: Character window created successfully");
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
        Response::error(format!("Failed to create character window: {}", e))
      }
    }
  }

  #[cfg(mobile)]
  #[allow(non_snake_case)]
  pub async fn createCharacterWindow(&self) -> Response {
    self
      .logger
      .debug("Service: Character window enabled on mobile - emitting state change");

    let _ = self.appHandle.emit("character-window-state-changed", true);

    Response::success(
      "Character window state updated on mobile".to_string(),
      serde_json::Value::Null,
    )
  }

  #[cfg(desktop)]
  #[allow(non_snake_case)]
  async fn buildCharacterWindow(&self) -> Result<(), Box<dyn std::error::Error>> {
    let characterWindow = WebviewWindowBuilder::new(
      &self.appHandle,
      "character",
      tauri::WebviewUrl::App("/character".into()),
    )
    .build()?;

    characterWindow.set_title("Character Window")?;

    let appState: tauri::State<'_, AppState> = self.appHandle.state();
    let mut subwindows = appState.characterWindow.lock().await;
    subwindows.insert("character".to_string());

    self.setupCharacterWindowCloseHandler(characterWindow.clone());

    let settingsController = appState.settingsController.lock().await;
    let settingsResponse = settingsController.loadSettings().await;
    if settingsResponse.status == Status::Success {
      self.logger.debug(&format!(
        "Character window created with theme: {}",
        settingsResponse.data.currentTheme
      ));
    }

    Ok(())
  }

  #[cfg(desktop)]
  #[allow(non_snake_case)]
  fn setupCharacterWindowCloseHandler(&self, characterWindow: WebviewWindow) {
    let appHandleClone = self.appHandle.clone();
    let loggerClone = self.logger.clone();

    characterWindow.on_window_event(move |event| {
      if let tauri::WindowEvent::CloseRequested { .. } = event {
        let appHandleClone = appHandleClone.clone();
        let loggerClone = loggerClone.clone();

        tauri::async_runtime::spawn(async move {
          let appState: tauri::State<'_, AppState> = appHandleClone.state();
          let mut characterWindow = appState.characterWindow.lock().await;
          characterWindow.remove("character");

          let settingsController = appState.settingsController.lock().await;
          let settingsResponse = settingsController.loadSettings().await;

          if settingsResponse.status == Status::Success {
            let mut settings = settingsResponse.data;
            settings.characterWindowEnabled = false;

            let saveResult = settingsController.saveSettings(settings.clone()).await;

            if saveResult.status == Status::Success {
              loggerClone.info("Service: Character window closed - settings updated");
              let _ = appHandleClone.emit("character-window-state-changed", false);
            } else {
              loggerClone.error("Service: Character window closed - failed to update settings");
            }
          }
        });
      }
    });
  }

  #[cfg(desktop)]
  #[allow(non_snake_case)]
  pub async fn closeCharacterWindow(&self) -> Response {
    self
      .logger
      .debug("Service: Attempting to close character window");

    if let Some(characterWindow) = self.appHandle.get_webview_window("character") {
      match characterWindow.destroy() {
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
  #[allow(non_snake_case)]
  pub async fn closeCharacterWindow(&self) -> Response {
    self
      .logger
      .debug("Service: Character window disabled on mobile - emitting state change");

    let _ = self.appHandle.emit("character-window-state-changed", false);

    Response::success(
      "Character window state updated on mobile".to_string(),
      serde_json::Value::Null,
    )
  }

  #[allow(non_snake_case)]
  pub async fn setCharacterEmotion(&self, emotion: String) -> Response {
    #[cfg(desktop)]
    {
      self.logger.debug(&format!(
        "Service: Attempting to set character emotion to '{}'",
        emotion
      ));

      if let Some(characterWindow) = self.appHandle.get_webview_window("character") {
        let script = format!(
          r#"
          if (window.setCharacterEmotion) {{
            window.setCharacterEmotion("{}");
          }}"#,
          emotion
        );

        match characterWindow.eval(&script) {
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
