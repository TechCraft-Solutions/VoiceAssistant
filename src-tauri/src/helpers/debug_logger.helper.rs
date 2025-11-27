/* sys lib */
use crate::AppState;
use tauri::{AppHandle, Emitter, Manager};

/* models */
use crate::models::log_entry::LogEntry;

#[derive(Clone)]
#[allow(non_snake_case)]
pub struct Logger {
  pub appHandle: AppHandle,
}

#[allow(non_snake_case)]
impl Logger {
  pub fn new(appHandle: AppHandle) -> Self {
    Self { appHandle }
  }

  pub fn log(&self, level: &str, message: &str) {
    self.logWithTarget(level, message);
  }

  pub fn logWithTarget(&self, level: &str, message: &str) {
    let logEntry = LogEntry {
      level: level.to_string(),
      message: message.to_string(),
      timestamp: chrono::Utc::now().to_rfc3339(),
    };

    if let Err(e) = self.appHandle.emit("app-log", logEntry.clone()) {
      let _ = self.appHandle.emit(
        "app-log",
        LogEntry {
          level: "ERROR".to_string(),
          message: format!("Failed to emit log event to all windows: {}", e),
          timestamp: chrono::Utc::now().to_rfc3339(),
        },
      );
    }

    let _ = self.appHandle.emit_to("debug", "app-log", logEntry.clone());
  }

  pub fn debug(&self, message: &str) {
    self.log("DEBUG", message);
  }

  pub fn info(&self, message: &str) {
    self.log("INFO", message);
  }

  pub fn warn(&self, message: &str) {
    self.log("WARN", message);
  }

  pub fn error(&self, message: &str) {
    self.log("ERROR", message);
  }

  pub fn success(&self, message: &str) {
    self.log("SUCCESS", message);
  }
}

#[allow(non_snake_case)]
#[tauri::command]
pub async fn enableDebugWindow(appHandle: AppHandle) {
  if let Err(e) = createDebugWindow(&appHandle).await {
    let _ = appHandle.emit(
      "app-log",
      LogEntry {
        level: "ERROR".to_string(),
        message: format!("Failed to create debug window: {}", e),
        timestamp: chrono::Utc::now().to_rfc3339(),
      },
    );
  }
}

#[allow(non_snake_case)]
#[tauri::command]
pub async fn closeDebugWindow(appHandle: AppHandle) {
  if let Some(debugWindow) = appHandle.get_webview_window("debug") {
    let _ = debugWindow.close();
  }
}

#[allow(non_snake_case)]
pub async fn createDebugWindow(appHandle: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
  if appHandle.get_webview_window("debug").is_some() {
    return Ok(());
  }

  let debugWindow =
    tauri::WebviewWindowBuilder::new(appHandle, "debug", tauri::WebviewUrl::App("/debug".into()))
      .title("Debug Console")
      .inner_size(800.0, 600.0)
      .resizable(true)
      .build()?;

  let appState: tauri::State<'_, AppState> = appHandle.state();
  let mut subwindows = appState.subwindows.lock().await;
  subwindows.insert("debug".to_string());

  let appHandleClone = appHandle.clone();
  debugWindow.on_window_event(move |event| {
    if let tauri::WindowEvent::CloseRequested { .. } = event {
      let appHandleClone = appHandleClone.clone();
      tauri::async_runtime::spawn(async move {
        let appState: tauri::State<'_, AppState> = appHandleClone.state();
        let mut subwindows = appState.subwindows.lock().await;
        subwindows.remove("debug");

        let settingsController = appState.settingsController.lock().await;
        let settingsResponse = settingsController.loadSettings().await;
        if settingsResponse.status == crate::models::response::Status::Success {
          let mut settings = settingsResponse.data;
          settings.debugWindowEnabled = false;

          let _ = settingsController.saveSettings(settings.clone()).await;

          // Log the change instead of emitting settings-changed
          let logger = appState.logger.clone();
          logger.info("Debug window closed - debug window enabled state updated");
        }
      });
    }
  });

  let appState: tauri::State<'_, AppState> = appHandle.state();
  let settingsController = appState.settingsController.lock().await;
  let settingsResponse = settingsController.loadSettings().await;
  if settingsResponse.status == crate::models::response::Status::Success {
    let logger = appState.logger.clone();
    logger.debug(&format!(
      "Debug window created with theme: {}",
      settingsResponse.data.currentTheme
    ));
  }

  Ok(())
}
