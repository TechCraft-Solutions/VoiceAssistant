/* sys lib */
use async_trait::async_trait;
use cpal::traits::{DeviceTrait, HostTrait};
use serde_json;
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Listener};
use tauri_plugin_stt::{ListenConfig, RecognitionResult, SttExt};
use tokio::sync::mpsc;

/* helpers */
use crate::helpers::debug_logger::Logger;

/* traits */
use crate::traits::stt::SttServiceTrait;

pub struct TauriSttService {
  pub app_handle: AppHandle,
  logger: Logger,
  resultTx: mpsc::UnboundedSender<String>,
  resultRx: Arc<Mutex<mpsc::UnboundedReceiver<String>>>,
  deviceName: Option<String>,
}

impl TauriSttService {
  pub fn new(app_handle: AppHandle, logger: Logger, deviceName: Option<String>) -> Self {
    let (tx, rx) = mpsc::unbounded_channel();
    let service = TauriSttService {
      app_handle: app_handle.clone(),
      logger,
      resultTx: tx,
      resultRx: Arc::new(Mutex::new(rx)),
      deviceName,
    };

    let resultTxClone = service.resultTx.clone();
    app_handle.listen("stt://result", move |event| {
      if let Ok(result) = serde_json::from_str::<RecognitionResult>(event.payload()) {
        if result.is_final && !result.transcript.is_empty() {
          let _ = resultTxClone.send(result.transcript);
        }
      }
    });

    service
  }

  pub async fn start_recognitionInternal(
    app_handle: AppHandle,
    _deviceName: Option<String>,
    logger: Logger,
    language: Option<String>,
  ) -> Result<(), String> {
    let config = ListenConfig {
      continuous: true,
      interim_results: false,
      language,
      ..Default::default()
    };

    logger.debug("Tauri STT: Starting listening via plugin");
    app_handle
      .stt()
      .start_listening(config)
      .map_err(|e| e.to_string())
  }

  pub async fn stop_recognitionInternal(
    app_handle: AppHandle,
    logger: Logger,
  ) -> Result<(), String> {
    logger.debug("Tauri STT: Stopping listening via plugin");
    app_handle.stt().stop_listening().map_err(|e| e.to_string())
  }
}

#[async_trait]
impl SttServiceTrait for TauriSttService {
  async fn recognize_speech(
    &self,
    _audio_bytes: &[i16],
    _language: &str,
  ) -> Result<String, String> {
    let mut rx = self.resultRx.lock().unwrap();
    match rx.try_recv() {
      Ok(text) => Ok(text),
      Err(mpsc::error::TryRecvError::Empty) => Ok("".to_string()),
      Err(e) => Err(format!("Channel error: {}", e)),
    }
  }

  async fn start(&self, language: &str) -> Result<(), String> {
    let langCode = match language {
      "Russian" => "ru-RU",
      _ => "en-US",
    };
    Self::start_recognitionInternal(
      self.app_handle.clone(),
      self.deviceName.clone(),
      self.logger.clone(),
      Some(langCode.to_string()),
    )
    .await
  }

  async fn stop(&self) -> Result<(), String> {
    Self::stop_recognitionInternal(self.app_handle.clone(), self.logger.clone()).await
  }

  fn get_provider_name(&self) -> &'static str {
    "Tauri STT"
  }
}

#[tauri::command]
pub async fn start_tauri_stt_recognition(
  app_handle: AppHandle,
  deviceName: Option<String>,
  language: Option<String>,
) -> Result<(), String> {
  let logger = Logger::new(app_handle.clone());
  TauriSttService::start_recognitionInternal(app_handle, deviceName, logger, language).await
}

#[tauri::command]
pub async fn stop_tauri_stt_recognition(app_handle: AppHandle) -> Result<(), String> {
  let logger = Logger::new(app_handle.clone());
  TauriSttService::stop_recognitionInternal(app_handle, logger).await
}

#[tauri::command]
pub async fn get_input_devices() -> Result<Vec<String>, String> {
  let mut deviceNames = Vec::new();

  for host_id in cpal::available_hosts() {
    let host = cpal::host_from_id(host_id).map_err(|e| e.to_string())?;
    if let Ok(devices) = host.input_devices() {
      for device in devices {
        if let Ok(name) = device.description().map(|d| d.name().to_string()) {
          deviceNames.push(name);
        }
      }
    }
  }

  deviceNames.sort();
  deviceNames.dedup();

  if deviceNames.is_empty() {
    deviceNames.push("default".to_string());
  }

  Ok(deviceNames)
}
