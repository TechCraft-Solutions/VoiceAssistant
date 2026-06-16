/* sys lib */
use tauri::AppHandle;

/* helpers */
use crate::helpers::debug_logger::Logger;
use crate::services::base_subwindow::SubwindowService;

/* models */
use crate::models::response::Response;

pub struct DebugWindowService {
  inner: SubwindowService,
}

impl DebugWindowService {
  pub fn new(app_handle: AppHandle, logger: Logger) -> Self {
    Self {
      inner: SubwindowService::new(
        app_handle,
        logger,
        "debug",
        "Debug Console",
        "debug_window_enabled",
        "debug-window-state-changed",
      ),
    }
  }

  pub async fn create_debug_window(&self) -> Response {
    self.inner.create_window().await
  }

  pub async fn close_debug_window(&self) -> Response {
    self.inner.close_window().await
  }
}
