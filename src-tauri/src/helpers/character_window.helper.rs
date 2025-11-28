/* sys lib */
use tauri::{AppHandle, Manager};

/* models */
use crate::models::response::Response;

#[derive(Clone)]
#[allow(non_snake_case)]
pub struct CharacterAnimationHelper {
  appHandle: AppHandle,
}

impl CharacterAnimationHelper {
  #[allow(non_snake_case)]
  pub fn new(appHandle: AppHandle) -> Self {
    Self { appHandle }
  }

  #[allow(non_snake_case)]
  pub async fn setCharacterEmotion(&self, emotion: &str) -> Response {
    // Get the character window to apply the animation
    if let Some(window) = self.appHandle.get_webview_window("character") {
      let script = format!(
        r#"if (window.setCharacterEmotion) {{
          window.setCharacterEmotion("{}");
        }}"#,
        emotion
      );

      match window.eval(&script) {
        Ok(_) => Response::success(
          format!("Emotion '{}' set successfully", emotion),
          serde_json::Value::Null,
        ),
        Err(e) => Response::error(format!("Failed to execute emotion script: {}", e)),
      }
    } else {
      Response::error("Character window does not exist".to_string())
    }
  }

  #[allow(non_snake_case)]
  pub async fn playAnimation(&self, animationName: &str) -> Response {
    if let Some(window) = self.appHandle.get_webview_window("character") {
      let script = format!(
        r#"if (window.playAnimation) {{
          window.playAnimation("{}");
        }} else if (window.setCharacterEmotion) {{
          // Fallback to emotion if playAnimation doesn't exist
          window.setCharacterEmotion("{}");
        }}"#,
        animationName, animationName
      );

      match window.eval(&script) {
        Ok(_) => Response::success(
          format!("Animation '{}' triggered successfully", animationName),
          serde_json::Value::Null,
        ),
        Err(e) => Response::error(format!("Failed to execute animation script: {}", e)),
      }
    } else {
      Response::error("Character window does not exist".to_string())
    }
  }

  #[allow(non_snake_case)]
  pub async fn resetToIdleAnimation(&self) -> Response {
    if let Some(window) = self.appHandle.get_webview_window("character") {
      let script = r#"if (window.setCharacterEmotion) {
          window.setCharacterEmotion("idle");
        }"#;

      match window.eval(script) {
        Ok(_) => Response::success(
          "Idle animation set successfully".to_string(),
          serde_json::Value::Null,
        ),
        Err(e) => Response::error(format!("Failed to execute idle animation script: {}", e)),
      }
    } else {
      Response::error("Character window does not exist".to_string())
    }
  }

  #[allow(non_snake_case)]
  pub async fn sendCustomAnimationSignal(&self, signal: &str, data: Option<&str>) -> Response {
    if let Some(window) = self.appHandle.get_webview_window("character") {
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
        Ok(_) => Response::success(
          format!("Animation signal '{}' sent successfully", signal),
          serde_json::Value::Null,
        ),
        Err(e) => Response::error(format!("Failed to execute animation signal script: {}", e)),
      }
    } else {
      Response::error("Character window does not exist".to_string())
    }
  }
}
