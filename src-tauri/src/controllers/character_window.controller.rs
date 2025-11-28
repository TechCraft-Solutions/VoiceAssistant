/* sys lib */
use std::sync::Arc;
use tokio::sync::Mutex;

/* models */
use crate::models::response::{Response, Status};

/* services */
use crate::services::character_window::CharacterWindowService;

/* helpers */
use crate::helpers::debug_logger::Logger;

#[allow(non_snake_case)]
pub struct CharacterWindowController {
  characterWindowService: Arc<Mutex<CharacterWindowService>>,
  logger: Logger,
}

impl CharacterWindowController {
  #[allow(non_snake_case)]
  pub fn new(characterWindowService: Arc<Mutex<CharacterWindowService>>, logger: Logger) -> Self {
    Self {
      characterWindowService,
      logger,
    }
  }

  #[allow(non_snake_case)]
  pub async fn createCharacterWindow(&self) -> Response {
    self
      .logger
      .debug("Controller: Attempting to create character window");

    let service = self.characterWindowService.lock().await;
    let result = service.createCharacterWindow().await;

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
  pub async fn closeCharacterWindow(&self) -> Response {
    self
      .logger
      .debug("Controller: Attempting to close character window");

    let service = self.characterWindowService.lock().await;
    let result = service.closeCharacterWindow().await;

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
  pub async fn getCharacterWindowPosition(&self) -> Response<(f64, f64)> {
    self
      .logger
      .debug("Controller: Attempting to get character window position");

    let service = self.characterWindowService.lock().await;
    let result = service.getCharacterWindowPosition().await;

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
  pub async fn setCharacterWindowPosition(&self, x: f64, y: f64) -> Response {
    self.logger.debug(&format!(
      "Controller: Attempting to set character window position to ({}, {})",
      x, y
    ));

    let service = self.characterWindowService.lock().await;
    let result = service.setCharacterWindowPosition(x, y).await;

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
  pub async fn showCharacterWindow(&self) -> Response {
    self
      .logger
      .debug("Controller: Attempting to show character window");

    let service = self.characterWindowService.lock().await;
    let result = service.showCharacterWindow().await;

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
  pub async fn hideCharacterWindow(&self) -> Response {
    self
      .logger
      .debug("Controller: Attempting to hide character window");

    let service = self.characterWindowService.lock().await;
    let result = service.hideCharacterWindow().await;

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
  pub async fn toggleCharacterWindow(&self) -> Response {
    self
      .logger
      .debug("Controller: Attempting to toggle character window");

    let service = self.characterWindowService.lock().await;
    let result = service.toggleCharacterWindow().await;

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
  pub async fn setCharacterEmotion(&self, emotion: String) -> Response {
    self.logger.debug(&format!(
      "Controller: Attempting to set character emotion to '{}'",
      emotion
    ));

    let service = self.characterWindowService.lock().await;
    let result = service.setCharacterEmotion(emotion).await;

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
  pub async fn isCharacterWindowOpen(&self) -> bool {
    self
      .logger
      .debug("Controller: Checking if character window is open");

    let service = self.characterWindowService.lock().await;
    let is_open = service.isCharacterWindowOpen().await;

    self.logger.debug(&format!(
      "Controller: Character window is open: {}",
      is_open
    ));

    is_open
  }
}
