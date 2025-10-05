/* sys lib */
use std::sync::Arc;
use tauri::AppHandle;
use tokio::sync::Mutex;

/* models */
use crate::models::response::Response;

/* services */
use crate::services::tts::TtsService;

#[allow(non_snake_case)]
pub struct TtsController {
  pub ttsService: Arc<Mutex<TtsService>>,
}

impl TtsController {
  #[allow(non_snake_case)]
  pub fn new(ttsService: Arc<Mutex<TtsService>>) -> Self {
    Self { ttsService }
  }

  #[allow(non_snake_case)]
  pub async fn speakText(&self, _app: AppHandle, text: String) -> Response {
    let ttsServiceArc = self.ttsService.clone();
    match tokio::spawn(async move {
      let mut service = ttsServiceArc.lock().await;
      service.speak(&text).await
    })
    .await
    {
      Ok(response) => response,
      Err(e) => Response::error(format!("Task failed: {}", e)),
    }
  }
}
