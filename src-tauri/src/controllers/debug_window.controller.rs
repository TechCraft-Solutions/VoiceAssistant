/* sys lib */
use std::sync::Arc;
use tokio::sync::Mutex;

/* models */
use crate::models::response::{Response, Status};

/* services */
use crate::services::debug_window::DebugWindowService;

/* helpers */
use crate::helpers::debug_logger::Logger;

#[allow(non_snake_case)]
pub struct DebugWindowController {
  debugWindowService: Arc<Mutex<DebugWindowService>>,
  logger: Logger,
}

impl DebugWindowController {
  #[allow(non_snake_case)]
  pub fn new(debugWindowService: Arc<Mutex<DebugWindowService>>, logger: Logger) -> Self {
    Self {
      debugWindowService,
      logger,
    }
  }

  #[allow(non_snake_case)]
  pub async fn createDebugWindow(&self) -> Response {
    self
      .logger
      .debug("Controller: Attempting to create debug window");

    let service = self.debugWindowService.lock().await;
    let result = service.createDebugWindow().await;

    if result.status == Status::Success {
      self
        .logger
        .success(&format!("Controller: {}", result.message));
    } else {
      self
        .logger
        .error(&format!("Controller: {}", result.message));
    }

    result
  }

  #[allow(non_snake_case)]
  pub async fn closeDebugWindow(&self) -> Response {
    self
      .logger
      .debug("Controller: Attempting to close debug window");

    let service = self.debugWindowService.lock().await;
    let result = service.closeDebugWindow().await;

    if result.status == Status::Success {
      self
        .logger
        .success(&format!("Controller: {}", result.message));
    } else {
      self
        .logger
        .error(&format!("Controller: {}", result.message));
    }

    result
  }

  #[allow(non_snake_case)]
  pub async fn toggleDebugWindow(&self) -> Response {
    self.logger.debug("Controller: Toggling debug window");

    let service = self.debugWindowService.lock().await;
    let result = service.toggleDebugWindow().await;

    if result.status == Status::Success {
      self
        .logger
        .success(&format!("Controller: {}", result.message));
    } else {
      self
        .logger
        .error(&format!("Controller: {}", result.message));
    }

    result
  }

  #[allow(non_snake_case)]
  pub async fn isDebugWindowOpen(&self) -> bool {
    self
      .logger
      .debug("Controller: Checking if debug window is open");

    let service = self.debugWindowService.lock().await;
    let isOpen = service.isDebugWindowOpen().await;

    self
      .logger
      .debug(&format!("Controller: Debug window is open: {}", isOpen));

    isOpen
  }
}
