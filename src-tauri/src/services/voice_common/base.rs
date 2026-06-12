use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::{AppHandle, Emitter};
use tokio::sync::Mutex as TokioMutex;

use crate::helpers::debug_logger::Logger;
use crate::models::response::Response;
use crate::models::settings::SettingsModel;
use crate::models::voice_config::VoiceConfig;
use crate::services::tts::TtsService;
use crate::services::voice_helpers::AudioProcessor;

#[derive(Clone)]
pub struct VoiceServiceBase {
  pub config: VoiceConfig,
  pub listening: Arc<AtomicBool>,
  pub app_handle: Option<AppHandle>,
  pub tts_service: Option<Arc<TokioMutex<TtsService>>>,
  pub audio_processor: crate::services::voice_helpers::ContinuousSpeechProcessor,
  pub logger: Logger,
}

impl VoiceServiceBase {
  pub fn new(config: VoiceConfig, logger: Logger) -> Self {
    Self {
      config,
      listening: Arc::new(AtomicBool::new(false)),
      app_handle: None,
      tts_service: None,
      audio_processor: crate::services::voice_helpers::ContinuousSpeechProcessor::new(
        16000,
        false,
        logger.clone(),
      ),
      logger,
    }
  }

  pub fn is_listening(&self) -> bool {
    self.listening.load(Ordering::SeqCst)
  }

  pub fn set_from_settings(&mut self, settings: &SettingsModel) {
    self.logger.debug(&format!(
      "Voice Service: Updating configuration from settings, selected language: {}, wake word: {}",
      settings.selected_voice_language, settings.wake_word
    ));

    self.config.set_from_settings(settings);

    self.logger.success(&format!(
      "Voice Service: Configuration updated successfully, new language: {}",
      settings.selected_voice_language
    ));
  }

  pub fn check_wake_word(&self, text: &str) -> bool {
    text
      .to_lowercase()
      .contains(&self.config.wake_word.to_lowercase())
  }

  pub fn extract_command_after_wake_word(&self, text: &str) -> String {
    let text_lower = text.to_lowercase();
    let wake_word_lower = self.config.wake_word.to_lowercase();

    let mut command_part = text_lower.clone();
    if let Some(pos) = command_part.find(&wake_word_lower) {
      command_part = command_part[pos + wake_word_lower.len()..]
        .trim()
        .to_string();
    }
    command_part
  }

  pub fn stop_recognition_base(&mut self) {
    self.listening.store(false, Ordering::SeqCst);
    self.audio_processor.reset();
  }

  pub async fn stop_tts_and_audio(&self) {
    if let Some(ref tts_service) = self.tts_service {
      let tts = tts_service.lock().await;
      tts.stop_speech().await;
      tts.set_app_audio_capture_active(false);
      tts.set_microphone_active(false);
    }
  }

  pub fn emit_state_changed(&self, event_name: &str, is_listening: bool) {
    if let Some(ref app_handle) = self.app_handle {
      let _ = app_handle.emit(event_name, serde_json::json!({"isListening": is_listening}));
    }
  }
}

pub trait BaseVoiceService {
  fn start_recognition(&mut self) -> Response;
  fn stop_recognition(&mut self) -> Response;
  fn set_from_settings(&mut self, settings: &SettingsModel);
  fn is_listening(&self) -> bool;
  fn get_base(&self) -> &VoiceServiceBase;
  fn get_base_mut(&mut self) -> &mut VoiceServiceBase;
}
