/* sys lib */
use tauri::{AppHandle, Manager};

/* models */
use crate::models::response::{Response, Status};
use crate::utils::debug_logger::Logger;

#[derive(Clone)]
pub struct CharacterAnimationHelper {
  app_handle: AppHandle,
  logger: Logger,
}

impl CharacterAnimationHelper {
  pub fn new(app_handle: AppHandle, logger: Logger) -> Self {
    logger.debug("CharacterAnimationHelper: Initializing");
    Self { app_handle, logger }
  }

  pub async fn set_character_emotion(&self, emotion: &str) -> Response {
    self.logger.debug(&format!(
      "CharacterAnimationHelper: Setting emotion '{}'",
      emotion
    ));
    if let Some(window) = self.app_handle.get_webview_window("character") {
      let script = format!(
        r#"if (window.setCharacterEmotion) {{
          window.setCharacterEmotion("{}");
        }}"#,
        emotion
      );

      match window.eval(&script) {
        Ok(_) => {
          self.logger.success(&format!(
            "CharacterAnimationHelper: Emotion '{}' set successfully",
            emotion
          ));
          Response::success(
            format!("Emotion '{}' set successfully", emotion),
            serde_json::Value::Null,
          )
        }
        Err(e) => {
          self.logger.error(&format!(
            "CharacterAnimationHelper: Failed to execute emotion script: {}",
            e
          ));
          Response::<serde_json::Value>::error(
            crate::models::response::Status::Error,
            format!("Failed to execute emotion script: {}", e),
          )
        }
      }
    } else {
      self
        .logger
        .warn("CharacterAnimationHelper: Character window does not exist");
      Response::<serde_json::Value>::error(
        crate::models::response::Status::Error,
        "Character window does not exist".to_string(),
      )
    }
  }

  pub async fn play_animation(&self, animation_name: &str) -> Response {
    self.logger.debug(&format!(
      "CharacterAnimationHelper: Playing animation '{}'",
      animation_name
    ));
    if let Some(window) = self.app_handle.get_webview_window("character") {
      let script = format!(
        r#"if (window.playAnimation) {{
          window.playAnimation("{}");
        }} else if (window.setCharacterEmotion) {{
          window.setCharacterEmotion("{}");
        }}"#,
        animation_name, animation_name
      );

      match window.eval(&script) {
        Ok(_) => {
          self.logger.success(&format!(
            "CharacterAnimationHelper: Animation '{}' triggered successfully",
            animation_name
          ));
          Response::success(
            format!("Animation '{}' triggered successfully", animation_name),
            serde_json::Value::Null,
          )
        }
        Err(e) => {
          self.logger.error(&format!(
            "CharacterAnimationHelper: Failed to execute animation script: {}",
            e
          ));
          Response::error(
            Status::Error,
            format!("Failed to execute animation script: {}", e),
          )
        }
      }
    } else {
      self
        .logger
        .warn("CharacterAnimationHelper: Character window does not exist");
      Response::error(Status::Error, "Character window does not exist".to_string())
    }
  }

  pub async fn reset_to_idle_animation(&self) -> Response {
    self
      .logger
      .debug("CharacterAnimationHelper: Resetting to idle animation");
    if let Some(window) = self.app_handle.get_webview_window("character") {
      let script = r#"if (window.setCharacterEmotion) {
          window.setCharacterEmotion("idle");
        }"#;

      match window.eval(script) {
        Ok(_) => {
          self
            .logger
            .success("CharacterAnimationHelper: Idle animation set successfully");
          Response::success(
            "Idle animation set successfully".to_string(),
            serde_json::Value::Null,
          )
        }
        Err(e) => {
          self.logger.error(&format!(
            "CharacterAnimationHelper: Failed to execute idle animation script: {}",
            e
          ));
          Response::error(
            Status::Error,
            format!("Failed to execute idle animation script: {}", e),
          )
        }
      }
    } else {
      self
        .logger
        .warn("CharacterAnimationHelper: Character window does not exist");
      Response::error(Status::Error, "Character window does not exist".to_string())
    }
  }

  pub async fn send_custom_animation_signal(&self, signal: &str, data: Option<&str>) -> Response {
    self.logger.debug(&format!(
      "CharacterAnimationHelper: Sending custom animation signal '{}'",
      signal
    ));
    if let Some(window) = self.app_handle.get_webview_window("character") {
      let data_str = match data {
        Some(d) => format!("\"{}\"", d),
        None => "null".to_string(),
      };

      let script = format!(
        r#"if (window.handleAnimationSignal) {{
          window.handleAnimationSignal("{}", {});
        }} else {{
          console.log("Animation signal received: " + "{}" + " with data: " + {});
        }}"#,
        signal, data_str, signal, data_str
      );

      match window.eval(&script) {
        Ok(_) => {
          self.logger.success(&format!(
            "CharacterAnimationHelper: Animation signal '{}' sent successfully",
            signal
          ));
          Response::success(
            format!("Animation signal '{}' sent successfully", signal),
            serde_json::Value::Null,
          )
        }
        Err(e) => {
          self.logger.error(&format!(
            "CharacterAnimationHelper: Failed to execute animation signal script: {}",
            e
          ));
          Response::error(
            Status::Error,
            format!("Failed to execute animation signal script: {}", e),
          )
        }
      }
    } else {
      self
        .logger
        .warn("CharacterAnimationHelper: Character window does not exist");
      Response::error(Status::Error, "Character window does not exist".to_string())
    }
  }
}
