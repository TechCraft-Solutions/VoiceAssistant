/* sys lib */
use crate::AppState;
use tauri::AppHandle;
use tauri::Emitter;
#[cfg(desktop)]
use tauri::{Manager, WebviewWindow, WebviewWindowBuilder, WindowEvent};

/* helpers */
use crate::helpers::debug_logger::Logger;

/* models */
use crate::models::response::{Response, Status};

pub struct DebugWindowService {
  app_handle: AppHandle,
  logger: Logger,
}

impl DebugWindowService {
  pub fn new(app_handle: AppHandle, logger: Logger) -> Self {
    Self { app_handle, logger }
  }

  #[cfg(desktop)]
  pub async fn create_debug_window(&self) -> Response {
    self
      .logger
      .debug("[DEBUG_WINDOW] create_debug_window() called");
    self
      .logger
      .debug("Service: Attempting to create debug window");

    self
      .logger
      .debug("[DEBUG_WINDOW] Checking if debug window already exists...");
    if self.app_handle.get_webview_window("debug").is_some() {
      self.logger.warn("Service: Debug window already exists");
      return Response::error("Debug window already exists".to_string());
    }
    self
      .logger
      .debug("[DEBUG_WINDOW] No existing debug window, proceeding to build");

    self
      .logger
      .debug("[DEBUG_WINDOW] Calling build_debug_window()...");
    match self.build_debug_window().await {
      Ok(_) => {
        self
          .logger
          .success("Service: Debug window created successfully");
        self
          .logger
          .info("[DEBUG_WINDOW] build_debug_window succeeded");
        Response::success(
          "Debug window created successfully".to_string(),
          serde_json::Value::Null,
        )
      }
      Err(e) => {
        self
          .logger
          .error(&format!("Service: Failed to create debug window: {}", e));
        self.logger.error(&format!(
          "[DEBUG_WINDOW] build_debug_window failed with error: {}",
          e
        ));
        Response::error(format!("Failed to create debug window: {}", e))
      }
    }
  }

  #[cfg(mobile)]
  pub async fn create_debug_window(&self) -> Response {
    self
      .logger
      .debug("Service: Debug window enabled on mobile - emitting state change");

    let _ = self.app_handle.emit("debug-window-state-changed", true);

    Response::success(
      "Debug window state updated on mobile".to_string(),
      serde_json::Value::Null,
    )
  }

  #[cfg(desktop)]
  async fn build_debug_window(&self) -> Result<(), Box<dyn std::error::Error>> {
    self
      .logger
      .info("[DEBUG_WINDOW] build_debug_window: Starting...");
    self
      .logger
      .info("[DEBUG_WINDOW] build_debug_window: Creating WebviewWindowBuilder...");
    let debug_window = WebviewWindowBuilder::new(
      &self.app_handle,
      "debug",
      tauri::WebviewUrl::App("/debug".into()),
    )
    .build()?;
    self.logger.info(
      "[DEBUG_WINDOW] build_debug_window: WebviewWindowBuilder created, about to call build()...",
    );

    self
      .logger
      .debug("[DEBUG_WINDOW] build_debug_window: build() succeeded, setting title...");
    debug_window.set_title("Debug Console")?;
    self
      .logger
      .info("[DEBUG_WINDOW] build_debug_window: Title set to 'Debug Console'");

    self
      .logger
      .debug("[DEBUG_WINDOW] build_debug_window: Getting AppState to update subwindows...");
    let app_state: tauri::State<'_, AppState> = self.app_handle.state();
    let mut subwindows = app_state.debug_window.lock().await;
    subwindows.insert("debug".to_string());
    self
      .logger
      .info("[DEBUG_WINDOW] build_debug_window: Added 'debug' to subwindows set");

    self
      .setup_debug_window_close_handler(debug_window.clone())
      .await;
    self
      .logger
      .info("[DEBUG_WINDOW] build_debug_window: Close handler setup complete");

    self
      .logger
      .debug("[DEBUG_WINDOW] build_debug_window: Loading settings for theme...");
    let app_state: tauri::State<'_, AppState> = self.app_handle.state();
    let settings_controller = app_state.settings_controller.lock().await;
    let settings_response = settings_controller.load_settings().await;
    if settings_response.status == Status::Success {
      self.logger.debug(&format!(
        "Debug window created with theme: {}",
        settings_response.data.current_theme
      ));
    } else {
      self
        .logger
        .warn("[DEBUG_WINDOW] build_debug_window: Failed to load settings");
    }

    self
      .logger
      .info("[DEBUG_WINDOW] build_debug_window: Complete, returning Ok(())");
    Ok(())
  }

  #[cfg(desktop)]
  async fn setup_debug_window_close_handler(&self, debug_window: WebviewWindow) {
    let app_handle_clone = self.app_handle.clone();
    let logger_clone = self.logger.clone();

    debug_window.on_window_event(move |event| {
      if let WindowEvent::CloseRequested { .. } = event {
        let app_handle_clone = app_handle_clone.clone();
        let logger_clone = logger_clone.clone();

        tauri::async_runtime::spawn(async move {
          let app_state: tauri::State<'_, AppState> = app_handle_clone.state();
          let mut debug_window = app_state.debug_window.lock().await;
          debug_window.remove("debug");

          let settings_controller = app_state.settings_controller.lock().await;
          let settings_response = settings_controller.load_settings().await;

          if settings_response.status == Status::Success {
            let mut settings = settings_response.data;
            settings.debug_window_enabled = false;

            let save_result = settings_controller.save_settings(settings.clone()).await;

            if save_result.status == Status::Success {
              logger_clone.info("Service: Debug window closed - settings updated");
              let _ = app_handle_clone.emit("debug-window-state-changed", false);
            } else {
              logger_clone.error("Service: Debug window closed - failed to update settings");
            }
          }
        });
      }
    });
  }

  #[cfg(desktop)]
  pub async fn close_debug_window(&self) -> Response {
    self
      .logger
      .debug("Service: Attempting to close debug window");

    if let Some(debug_window) = self.app_handle.get_webview_window("debug") {
      match debug_window.destroy() {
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

  #[cfg(mobile)]
  pub async fn close_debug_window(&self) -> Response {
    self
      .logger
      .debug("Service: Debug window disabled on mobile - emitting state change");

    let _ = self.app_handle.emit("debug-window-state-changed", false);

    Response::success(
      "Debug window state updated on mobile".to_string(),
      serde_json::Value::Null,
    )
  }
}
