/* sys lib */
use crate::AppState;
use tauri::{AppHandle, Manager, WebviewWindow, WebviewWindowBuilder, WindowEvent};

/* helpers */
use crate::helpers::debug_logger::Logger;

/* models */
use crate::models::response::{Response, Status};

#[allow(non_snake_case)]
pub struct DebugWindowService {
  appHandle: AppHandle,
  logger: Logger,
}

impl DebugWindowService {
  #[allow(non_snake_case)]
  pub fn new(appHandle: AppHandle, logger: Logger) -> Self {
    Self { appHandle, logger }
  }

  #[allow(non_snake_case)]
  pub async fn createDebugWindow(&self) -> Response {
    self
      .logger
      .debug("Service: Attempting to create debug window");

    if self.appHandle.get_webview_window("debug").is_some() {
      self.logger.warn("Service: Debug window already exists");
      return Response::error("Debug window already exists".to_string());
    }

    match self.buildDebugWindow().await {
      Ok(_) => {
        self
          .logger
          .success("Service: Debug window created successfully");
        Response::success(
          "Debug window created successfully".to_string(),
          serde_json::Value::Null,
        )
      }
      Err(e) => {
        self
          .logger
          .error(&format!("Service: Failed to create debug window: {}", e));
        Response::error(format!("Failed to create debug window: {}", e))
      }
    }
  }

  #[allow(non_snake_case)]
  async fn buildDebugWindow(&self) -> Result<(), Box<dyn std::error::Error>> {
    let debugWindow = WebviewWindowBuilder::new(
      &self.appHandle,
      "debug",
      tauri::WebviewUrl::App("/debug".into()),
    )
    .title("Debug Console")
    .inner_size(800.0, 600.0)
    .resizable(true)
    .build()?;

    let appState: tauri::State<'_, AppState> = self.appHandle.state();
    let mut subwindows = appState.subwindows.lock().await;
    subwindows.insert("debug".to_string());

    self.setupWindowCloseHandler(debugWindow.clone()).await;

    let appState: tauri::State<'_, AppState> = self.appHandle.state();
    let settingsController = appState.settingsController.lock().await;
    let settingsResponse = settingsController.loadSettings().await;
    if settingsResponse.status == Status::Success {
      self.logger.debug(&format!(
        "Debug window created with theme: {}",
        settingsResponse.data.currentTheme
      ));
    }

    Ok(())
  }

  #[allow(non_snake_case)]
  async fn setupWindowCloseHandler(&self, debugWindow: WebviewWindow) {
    let appHandleClone = self.appHandle.clone();
    let loggerClone = self.logger.clone();

    debugWindow.on_window_event(move |event| {
      if let WindowEvent::CloseRequested { .. } = event {
        let appHandleClone = appHandleClone.clone();
        let loggerClone = loggerClone.clone();

        tauri::async_runtime::spawn(async move {
          let appState: tauri::State<'_, AppState> = appHandleClone.state();
          let mut subwindows = appState.subwindows.lock().await;
          subwindows.remove("debug");

          let settingsController = appState.settingsController.lock().await;
          let settingsResponse = settingsController.loadSettings().await;

          if settingsResponse.status == Status::Success {
            let mut settings = settingsResponse.data;
            settings.debugWindowEnabled = false;

            let saveResult = settingsController.saveSettings(settings.clone()).await;

            if saveResult.status == Status::Success {
              loggerClone.info("Service: Debug window closed - settings updated");
            } else {
              loggerClone.error("Service: Debug window closed - failed to update settings");
            }
          }
        });
      }
    });
  }

  #[allow(non_snake_case)]
  pub async fn closeDebugWindow(&self) -> Response {
    self
      .logger
      .debug("Service: Attempting to close debug window");

    if let Some(debugWindow) = self.appHandle.get_webview_window("debug") {
      match debugWindow.close() {
        Ok(_) => {
          self
            .logger
            .success("Service: Debug window closed successfully");
          Response::success(
            "Debug window closed successfully".to_string(),
            serde_json::Value::Null,
          )
        }
        Err(e) => {
          self
            .logger
            .error(&format!("Service: Failed to close debug window: {}", e));
          Response::error(format!("Failed to close debug window: {}", e))
        }
      }
    } else {
      self.logger.warn("Service: No debug window found to close");
      Response::error("No debug window found".to_string())
    }
  }

  #[allow(non_snake_case)]
  pub async fn toggleDebugWindow(&self) -> Response {
    self.logger.debug("Service: Toggling debug window");

    if self.appHandle.get_webview_window("debug").is_some() {
      self.closeDebugWindow().await
    } else {
      self.createDebugWindow().await
    }
  }

  #[allow(non_snake_case)]
  pub async fn isDebugWindowOpen(&self) -> bool {
    self.appHandle.get_webview_window("debug").is_some()
  }
}
