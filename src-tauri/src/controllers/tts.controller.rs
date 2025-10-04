/* sys lib */
use serde_json::{to_value, Value};
use std::sync::Arc;
use tauri::{AppHandle, State};
use tokio::sync::Mutex;

/* helpers */
use crate::helpers::file::FileHelper;

/* models */
use crate::models::{
  response::{Response, Status},
  tts_config::TtsConfig,
};

/* services */
use crate::services::tts::TtsService;

pub struct TtsController;

impl TtsController {
  #[allow(non_snake_case)]
  pub async fn saveTtsConfig(
    app: AppHandle,
    config: TtsConfig,
    ttsService: State<'_, Arc<Mutex<TtsService>>>,
  ) -> Response {
    match FileHelper::saveTtsConfigToFile(&app, &config) {
      Ok(_) => {
        let mut service = ttsService.lock().await;
        service.updateConfig(config);
        Response::new(
          Status::Success,
          "TTS configuration saved and updated successfully.".to_string(),
          Value::Null,
        )
      }
      Err(e) => Response::new(
        Status::Error,
        format!("Failed to save TTS configuration: {}", e),
        Value::Null,
      ),
    }
  }

  #[allow(non_snake_case)]
  pub async fn loadTtsConfig(
    app: AppHandle,
    ttsService: State<'_, Arc<Mutex<TtsService>>>,
  ) -> Response {
    match FileHelper::loadTtsConfigFromFile(&app) {
      Ok(config) => {
        let mut service = ttsService.lock().await;
        service.updateConfig(config.clone());
        Response::new(
          Status::Success,
          "TTS configuration loaded successfully.".to_string(),
          to_value(config).unwrap(),
        )
      }
      Err(e) => Response::new(
        Status::Error,
        format!("Failed to load TTS configuration: {}", e),
        Value::Null,
      ),
    }
  }

  #[allow(non_snake_case)]
  pub async fn speakText(
    _appHandle: AppHandle,
    ttsServiceState: State<'_, Arc<Mutex<TtsService>>>,
    text: String,
  ) -> Result<Response, String> {
    let ttsServiceArc = ttsServiceState.inner().clone();
    let audioDataResult = tokio::spawn(async move {
      let mut service = ttsServiceArc.lock().await;
      service.speak(&text).await
    })
    .await
    .map_err(|e| format!("Task failed: {}", e))?;

    match audioDataResult {
      Ok(audioData) => Ok(Response::new(
        Status::Success,
        format!("Successfully generated {} bytes of audio.", audioData.len()),
        Value::Null,
      )),
      Err(e) => Err(format!("Failed to generate speech: {}", e)),
    }
  }
}
