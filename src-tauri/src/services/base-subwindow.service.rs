use crate::models::response::{Response, Status};
use crate::utils::debug_logger::Logger;
use crate::AppState;
use tauri::WebviewWindow;
use tauri::{AppHandle, Emitter, Manager};

#[cfg(desktop)]
use tauri::WebviewWindowBuilder;

pub struct SubwindowService {
  app_handle: AppHandle,
  logger: Logger,
  window_label: &'static str,
  window_title: &'static str,
  settings_key: &'static str,
  state_key: &'static str,
}

impl SubwindowService {
  pub fn new(
    app_handle: AppHandle,
    logger: Logger,
    window_label: &'static str,
    window_title: &'static str,
    settings_key: &'static str,
    state_key: &'static str,
  ) -> Self {
    Self {
      app_handle,
      logger,
      window_label,
      window_title,
      settings_key,
      state_key,
    }
  }

  #[cfg(desktop)]
  pub async fn create_window(&self) -> Response {
    self
      .logger
      .debug(&format!("create_{}_window() called", self.window_label));
    self.logger.debug(&format!(
      "Service: Attempting to create {} window",
      self.window_label
    ));

    self.logger.debug(&format!(
      "Checking if {} window already exists...",
      self.window_label
    ));
    if self
      .app_handle
      .get_webview_window(self.window_label)
      .is_some()
    {
      self.logger.warn(&format!(
        "Service: {} window already exists",
        self.window_label
      ));
      return Response::error(
        Status::Error,
        format!("{} window already exists", self.window_label),
      );
    }
    self.logger.debug(&format!(
      "No existing {} window, proceeding to build",
      self.window_label
    ));

    self.logger.debug("Calling build_window()...");
    match self.build_window().await {
      Ok(_) => {
        self.logger.success(&format!(
          "Service: {} window created successfully",
          self.window_label
        ));
        self.logger.info("build_window succeeded");
        Response::success(
          format!("{} window created successfully", self.window_title),
          serde_json::Value::Null,
        )
      }
      Err(e) => {
        self.logger.error(&format!(
          "Service: Failed to create {} window: {}",
          self.window_label, e
        ));
        self
          .logger
          .error(&format!("build_window failed with error: {}", e));
        Response::error(
          Status::Error,
          format!("Failed to create {} window: {}", self.window_label, e),
        )
      }
    }
  }

  #[cfg(mobile)]
  pub async fn create_window(&self) -> Response {
    self.logger.debug(&format!(
      "Service: {} window enabled on mobile - emitting state change",
      self.window_label
    ));

    let _ = self.app_handle.emit(self.state_key, true);

    Response::success(
      format!("{} window state updated on mobile", self.window_title),
      serde_json::Value::Null,
    )
  }

  #[cfg(desktop)]
  async fn build_window(&self) -> Result<(), Box<dyn std::error::Error>> {
    self.logger.info("build_window: Starting...");
    self
      .logger
      .info("build_window: Creating WebviewWindowBuilder...");
    let window = WebviewWindowBuilder::new(
      &self.app_handle,
      self.window_label,
      tauri::WebviewUrl::App(format!("/{}", self.window_label).into()),
    )
    .build()?;
    self
      .logger
      .info("build_window: WebviewWindowBuilder created, about to call build()...");

    self
      .logger
      .debug("build_window: build() succeeded, setting title...");
    window.set_title(self.window_title)?;
    self.logger.info(&format!(
      "build_window: Title set to '{}'",
      self.window_title
    ));

    self
      .logger
      .debug("build_window: Getting AppState to update subwindows...");
    let app_state: tauri::State<'_, AppState> = self.app_handle.state();
    let mut subwindows = match self.state_key {
      "character-window-state-changed" => app_state.character_window.lock().await,
      "debug-window-state-changed" => app_state.debug_window.lock().await,
      _ => return Err("Unknown state key".into()),
    };
    subwindows.insert(self.window_label.to_string());
    self.logger.info(&format!(
      "build_window: Added '{}' to subwindows set",
      self.window_label
    ));

    self.setup_close_handler(window.clone());
    self
      .logger
      .info("build_window: Close handler setup complete");

    self
      .logger
      .debug("build_window: Loading settings for theme...");
    let app_state: tauri::State<'_, AppState> = self.app_handle.state();
    let settings_service = app_state.settings_state.service.clone();
    let settings_response = settings_service.load_settings().await;
    if settings_response.status == Status::Success {
      self.logger.debug(&format!(
        "{} created with theme: {}",
        self.window_title, settings_response.data.current_theme
      ));
    } else {
      self.logger.warn("build_window: Failed to load settings");
    }

    self.logger.info("build_window: Complete, returning Ok(())");
    Ok(())
  }

  #[cfg(desktop)]
  fn setup_close_handler(&self, window: WebviewWindow) {
    let app_handle_clone = self.app_handle.clone();
    let logger_clone = self.logger.clone();
    let state_key_str = self.state_key.to_string();
    let settings_key_str = self.settings_key.to_string();
    let window_label_str = self.window_label.to_string();

    let state_key = state_key_str.clone();
    let settings_key = settings_key_str.clone();
    let window_label = window_label_str.clone();

    window.on_window_event(move |event| {
      if let tauri::WindowEvent::CloseRequested { .. } = event {
        let app_handle_clone = app_handle_clone.clone();
        let logger_clone = logger_clone.clone();
        let state_key = state_key.clone();
        let settings_key = settings_key.clone();
        let window_label = window_label.clone();

        tauri::async_runtime::spawn(async move {
          let app_state: tauri::State<'_, AppState> = app_handle_clone.state();
          let mut subwindows = match state_key.as_str() {
            "character-window-state-changed" => app_state.character_window.lock().await,
            "debug-window-state-changed" => app_state.debug_window.lock().await,
            _ => return,
          };
          subwindows.remove(&window_label);

          let settings_service = app_state.settings_state.service.clone();
          let settings_response = settings_service.load_settings().await;

          if settings_response.status == Status::Success {
            let mut settings = settings_response.data;
            match settings_key.as_str() {
              "character_window_enabled" => settings.character_window_enabled = false,
              "debug_window_enabled" => settings.debug_window_enabled = false,
              _ => return,
            }

            let save_result = settings_service.save_settings(settings.clone()).await;

            if save_result.status == Status::Success {
              logger_clone.info(&format!(
                "Service: {} window closed - settings updated",
                window_label
              ));
              let _ = app_handle_clone.emit(&state_key, false);
            } else {
              logger_clone.error(&format!(
                "Service: {} window closed - failed to update settings",
                window_label
              ));
            }
          }
        });
      }
    });
  }

  #[cfg(desktop)]
  pub async fn close_window(&self) -> Response {
    self.logger.debug(&format!(
      "Service: Attempting to close {} window",
      self.window_label
    ));

    if let Some(window) = self.app_handle.get_webview_window(self.window_label) {
      match window.destroy() {
        Ok(_) => {
          self.logger.success(&format!(
            "Service: {} window closed successfully",
            self.window_label
          ));
          Response::success(
            format!("{} window closed successfully", self.window_title),
            serde_json::Value::Null,
          )
        }
        Err(e) => {
          self.logger.error(&format!(
            "Service: Failed to close {} window: {}",
            self.window_label, e
          ));
          Response::error(
            Status::Error,
            format!("Failed to close {} window: {}", self.window_label, e),
          )
        }
      }
    } else {
      self.logger.warn(&format!(
        "Service: No {} window found to close",
        self.window_label
      ));
      Response::error(
        Status::Error,
        format!("No {} window found", self.window_title),
      )
    }
  }

  #[cfg(mobile)]
  pub async fn close_window(&self) -> Response {
    self.logger.debug(&format!(
      "Service: {} window disabled on mobile - emitting state change",
      self.window_label
    ));

    let _ = self.app_handle.emit(self.state_key, false);

    Response::success(
      format!("{} window state updated on mobile", self.window_title),
      serde_json::Value::Null,
    )
  }

  #[cfg(desktop)]
  pub async fn evaluate_script(&self, script: &str) -> Response {
    self.logger.debug(&format!(
      "Service: Evaluating script in {} window",
      self.window_label
    ));

    if let Some(window) = self.app_handle.get_webview_window(self.window_label) {
      match window.eval(script) {
        Ok(_) => {
          self.logger.success(&format!(
            "Service: Script executed successfully in {} window",
            self.window_label
          ));
          Response::success(
            format!(
              "Script executed successfully in {} window",
              self.window_title
            ),
            serde_json::Value::Null,
          )
        }
        Err(e) => {
          self.logger.error(&format!(
            "Service: Failed to execute script in {} window: {}",
            self.window_label, e
          ));
          Response::error(Status::Error, format!("Failed to execute script: {}", e))
        }
      }
    } else {
      self
        .logger
        .warn(&format!("Service: No {} window found", self.window_label));
      Response::error(
        Status::Error,
        format!("No {} window found", self.window_title),
      )
    }
  }
}
