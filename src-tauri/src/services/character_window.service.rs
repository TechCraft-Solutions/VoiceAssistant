/* sys lib */
use tauri::AppHandle;

/* helpers */
use crate::helpers::debug_logger::Logger;
use crate::services::base_subwindow::SubwindowService;

/* models */
use crate::models::response::Response;

pub struct CharacterWindowService {
  inner: SubwindowService,
}

impl CharacterWindowService {
  pub fn new(app_handle: AppHandle, logger: Logger) -> Self {
    Self {
      inner: SubwindowService::new(
        app_handle,
        logger,
        "character",
        "Character Window",
        "character_window_enabled",
        "character-window-state-changed",
      ),
    }
  }

  pub async fn create_character_window(&self) -> Response {
    self.inner.create_window().await
  }

  pub async fn close_character_window(&self) -> Response {
    self.inner.close_window().await
  }

  pub async fn set_character_emotion(&self, emotion: String) -> Response {
    self
      .inner
      .evaluate_script(&format!(
        r#"
      if (window.setCharacterEmotion) {{
        window.setCharacterEmotion("{}");
      }}"#,
        emotion
      ))
      .await
  }
}
