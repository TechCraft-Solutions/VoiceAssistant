use async_trait::async_trait;
use cpal::traits::{DeviceTrait, HostTrait};
use serde_json;
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Listener};
use tauri_plugin_stt::{ListenConfig, RecognitionResult, SttExt};
use tokio::sync::mpsc;

use crate::helpers::debug_logger::Logger;
use crate::traits::base::ProviderTrait;
use crate::traits::stt::SttServiceTrait;

pub struct TauriSttService {
  pub app_handle: AppHandle,
  logger: Logger,
  result_tx: mpsc::UnboundedSender<String>,
  result_rx: Arc<Mutex<mpsc::UnboundedReceiver<String>>>,
  device_name: Option<String>,
}

impl TauriSttService {
  pub fn new(app_handle: AppHandle, logger: Logger, device_name: Option<String>) -> Self {
    let (tx, rx) = mpsc::unbounded_channel();
    let service = TauriSttService {
      app_handle: app_handle.clone(),
      logger,
      result_tx: tx,
      result_rx: Arc::new(Mutex::new(rx)),
      device_name,
    };

    let result_tx_clone = service.result_tx.clone();
    app_handle.listen("stt://result", move |event| {
      if let Ok(result) = serde_json::from_str::<RecognitionResult>(event.payload()) {
        if result.is_final && !result.transcript.is_empty() {
          let _ = result_tx_clone.send(result.transcript);
        }
      }
    });

    service
  }

  pub async fn start_recognition_internal(
    app_handle: AppHandle,
    _device_name: Option<String>,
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

  pub async fn stop_recognition_internal(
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
    let mut rx = self.result_rx.lock().unwrap();
    match rx.try_recv() {
      Ok(text) => Ok(text),
      Err(mpsc::error::TryRecvError::Empty) => Ok("".to_string()),
      Err(e) => Err(format!("Channel error: {}", e)),
    }
  }

  async fn start(&self, language: &str) -> Result<(), String> {
    let lang_code = match language {
      "Russian" => "ru-RU",
      _ => "en-US",
    };
    Self::start_recognition_internal(
      self.app_handle.clone(),
      self.device_name.clone(),
      self.logger.clone(),
      Some(lang_code.to_string()),
    )
    .await
  }

  async fn stop(&self) -> Result<(), String> {
    Self::stop_recognition_internal(self.app_handle.clone(), self.logger.clone()).await
  }
}

impl ProviderTrait for TauriSttService {
  fn get_provider_name(&self) -> &'static str {
    "Tauri STT"
  }
}

#[tauri::command]
pub async fn start_tauri_stt_recognition(
  app_handle: AppHandle,
  device_name: Option<String>,
  language: Option<String>,
) -> Result<(), String> {
  let logger = Logger::new(app_handle.clone());
  TauriSttService::start_recognition_internal(app_handle, device_name, logger, language).await
}

#[tauri::command]
pub async fn stop_tauri_stt_recognition(app_handle: AppHandle) -> Result<(), String> {
  let logger = Logger::new(app_handle.clone());
  TauriSttService::stop_recognition_internal(app_handle, logger).await
}

#[tauri::command]
pub async fn get_input_devices() -> Result<Vec<String>, String> {
  let mut device_names = Vec::new();

  for host_id in cpal::available_hosts() {
    let host = cpal::host_from_id(host_id).map_err(|e| e.to_string())?;
    if let Ok(devices) = host.input_devices() {
      for device in devices {
        if let Ok(name) = device.description().map(|d| d.name().to_string()) {
          device_names.push(name);
        }
      }
    }
  }

  device_names.sort();
  device_names.dedup();

  if device_names.is_empty() {
    device_names.push("default".to_string());
  }

  Ok(device_names)
}
