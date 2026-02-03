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

#[allow(non_snake_case)]
pub struct TauriSttService {
  pub appHandle: AppHandle,
  logger: Logger,
  resultTx: mpsc::UnboundedSender<String>,
  resultRx: Arc<Mutex<mpsc::UnboundedReceiver<String>>>,
  deviceName: Option<String>,
}

#[allow(non_snake_case)]
impl TauriSttService {
  pub fn new(appHandle: AppHandle, logger: Logger, deviceName: Option<String>) -> Self {
    let (tx, rx) = mpsc::unbounded_channel();
    let service = TauriSttService {
      appHandle: appHandle.clone(),
      logger,
      resultTx: tx,
      resultRx: Arc::new(Mutex::new(rx)),
      deviceName,
    };

    let resultTxClone = service.resultTx.clone();
    appHandle.listen("stt://result", move |event| {
      if let Ok(result) = serde_json::from_str::<RecognitionResult>(event.payload()) {
        if result.is_final && !result.transcript.is_empty() {
          let _ = resultTxClone.send(result.transcript);
        }
      }
    });

    service
  }

  pub async fn startRecognitionInternal(
    appHandle: AppHandle,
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
    appHandle
      .stt()
      .start_listening(config)
      .map_err(|e| e.to_string())
  }

  pub async fn stopRecognitionInternal(appHandle: AppHandle, logger: Logger) -> Result<(), String> {
    logger.debug("Tauri STT: Stopping listening via plugin");
    appHandle.stt().stop_listening().map_err(|e| e.to_string())
  }
}

#[async_trait]
#[allow(non_snake_case)]
impl SttServiceTrait for TauriSttService {
  async fn recognizeSpeech(&self, _audioBytes: &[i16], _language: &str) -> Result<String, String> {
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
    Self::startRecognitionInternal(
      self.appHandle.clone(),
      self.deviceName.clone(),
      self.logger.clone(),
      Some(langCode.to_string()),
    )
    .await
  }

  async fn stop(&self) -> Result<(), String> {
    Self::stopRecognitionInternal(self.appHandle.clone(), self.logger.clone()).await
  }

  fn getProviderName(&self) -> &'static str {
    "Tauri STT"
  }
}

#[tauri::command]
#[allow(non_snake_case)]
pub async fn startTauriSttRecognition(
  appHandle: AppHandle,
  deviceName: Option<String>,
  language: Option<String>,
) -> Result<(), String> {
  let logger = Logger::new(appHandle.clone());
  TauriSttService::startRecognitionInternal(appHandle, deviceName, logger, language).await
}

#[tauri::command]
#[allow(non_snake_case)]
pub async fn stopTauriSttRecognition(appHandle: AppHandle) -> Result<(), String> {
  let logger = Logger::new(appHandle.clone());
  TauriSttService::stopRecognitionInternal(appHandle, logger).await
}

#[tauri::command]
#[allow(non_snake_case)]
pub async fn getInputDevices() -> Result<Vec<String>, String> {
  let mut deviceNames = Vec::new();

  for host_id in cpal::available_hosts() {
    let host = cpal::host_from_id(host_id).map_err(|e| e.to_string())?;
    if let Ok(devices) = host.input_devices() {
      for device in devices {
        if let Ok(name) = device.name() {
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
