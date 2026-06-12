/* sys lib */
use lazy_static::lazy_static;
use std::sync::{
  atomic::{AtomicBool, Ordering},
  Arc,
};
use tauri::{AppHandle, Emitter};
use tokio::sync::Mutex as TokioMutex;

lazy_static! {
  pub static ref VLM_VOICE_ENABLED: Arc<AtomicBool> = Arc::new(AtomicBool::new(true));
}

/* models */
use crate::models::{response::Response, settings::SettingsModel, voice_config::VoiceConfig};

/* services */
use crate::services::{
  command::CommandService,
  stt::SttService,
  tts::TtsService,
  vlm::VlmService,
  vlm_command::VlmCommandService,
  voice_common::VoiceCommon,
  voice_helpers::{AudioProcessor, ContinuousSpeechProcessor},
};

/* helpers */
use crate::helpers::{common::CommonHelper, debug_logger::Logger};

#[derive(Debug, Clone)]
pub struct VlmCaptureState {
  pub window_id: Option<u32>,
  pub capture_mode: CaptureMode,
}

#[derive(Debug, Clone)]
pub enum CaptureMode {
  EntireScreen,
  SpecificWindow,
}

#[derive(Debug, Clone)]
pub enum VlmVoiceState {
  VlmStandby,
  VlmChat,
}

pub struct VlmVoiceService {
  config: VoiceConfig,
  state: VlmVoiceState,
  listening: Arc<AtomicBool>,
  app_handle: Option<AppHandle>,
  tts_service: Option<Arc<TokioMutex<TtsService>>>,
  stt_service: Option<Arc<TokioMutex<SttService>>>,
  vlm_service: Option<Arc<TokioMutex<VlmService>>>,
  vlm_command_service: Option<Arc<TokioMutex<VlmCommandService>>>,
  command_service: Option<Arc<TokioMutex<CommandService>>>,
  vlm_capture_state: Arc<TokioMutex<VlmCaptureState>>,
  audio_processor: ContinuousSpeechProcessor,
  logger: Logger,
}

impl VlmVoiceService {
  pub fn new(
    config: VoiceConfig,
    command_service: Arc<TokioMutex<CommandService>>,
    stt_service: Arc<TokioMutex<SttService>>,
    logger: Logger,
  ) -> Self {
    Self {
      config,
      state: VlmVoiceState::VlmStandby,
      listening: Arc::new(AtomicBool::new(false)),
      app_handle: None,
      tts_service: None,
      stt_service: Some(stt_service),
      vlm_service: None,
      vlm_command_service: None,
      command_service: Some(command_service),
      vlm_capture_state: Arc::new(TokioMutex::new(VlmCaptureState {
        window_id: None,
        capture_mode: CaptureMode::EntireScreen,
      })),
      audio_processor: ContinuousSpeechProcessor::newWithSource(16000, true, false, logger.clone()),
      logger,
    }
  }

  pub fn set_services(
    &mut self,
    app_handle: AppHandle,
    tts_service: Arc<TokioMutex<TtsService>>,
    vlm_service: Arc<TokioMutex<VlmService>>,
    vlm_command_service: Arc<TokioMutex<VlmCommandService>>,
  ) {
    self.app_handle = Some(app_handle);
    self.tts_service = Some(tts_service);
    self.vlm_service = Some(vlm_service);
    self.vlm_command_service = Some(vlm_command_service);
  }

  pub async fn set_vlm_capture_state(&self, window_id: Option<u32>, capture_mode: CaptureMode) {
    self.logger.debug(&format!(
      "VLM Voice Service: Setting VLM capture state, window_id: {:?}, capture_mode: {:?}",
      window_id, capture_mode
    ));

    let mut state = self.vlm_capture_state.lock().await;
    state.window_id = window_id;
    state.capture_mode = capture_mode;

    self.logger.success(&format!(
      "VLM Voice Service: VLM capture state set successfully, window_id: {:?}, mode: {:?}",
      state.window_id, state.capture_mode
    ));
  }

  pub async fn get_vlm_capture_state(&self) -> VlmCaptureState {
    self.vlm_capture_state.lock().await.clone()
  }

  pub fn set_from_settings(&mut self, settings: &SettingsModel) {
    self.logger.debug(&format!(
      "VLM Voice Service: Updating configuration from settings, selected language: {}, wake word: {}",
      settings.selected_voice_language, settings.wake_word
    ));

    self.config.set_from_settings(settings);

    self.logger.success(&format!(
      "VLM Voice Service: Configuration updated successfully, new language: {}",
      settings.selected_voice_language
    ));
  }

  pub async fn start_recognition(&mut self) -> Response {
    self.logger.debug("Starting VLM voice recognition");

    if self.listening.load(Ordering::SeqCst) {
      self
        .logger
        .warn("Failed to start VLM voice recognition - already listening");

      return Response::error("Already listening".to_string());
    }

    if self.app_handle.is_none()
      || self.tts_service.is_none()
      || self.stt_service.is_none()
      || self.vlm_service.is_none()
      || self.vlm_command_service.is_none()
      || self.command_service.is_none()
    {
      self
        .logger
        .error("VLM voice recognition failed to start - services not initialized");

      return Response::error("Services not initialized".to_string());
    }

    self.listening.store(true, Ordering::SeqCst);
    self.audio_processor.reset();

    VLM_VOICE_ENABLED.store(true, Ordering::SeqCst);

    if let Some(tts_service) = &self.tts_service {
      let tts = tts_service.lock().await;
      tts.set_app_audio_capture_active(false);
      tts.set_microphone_active(true);

      let _ = tts.play_audio_file("audio/ready_vlm_commands.wav").await;
    }

    let _ = self.app_handle.as_ref().unwrap().emit(
      "VlmVoskStateChanged",
      serde_json::json!({"isListening": true}),
    );

    let listening = self.listening.clone();
    let app_handle = self.app_handle.as_ref().unwrap().clone();
    let config = self.config.clone();
    let tts_service = self.tts_service.as_ref().unwrap().clone();
    let stt_service = self.stt_service.as_ref().unwrap().clone();
    let vlm_service = self.vlm_service.as_ref().unwrap().clone();
    let vlm_command_service = self.vlm_command_service.as_ref().unwrap().clone();
    let command_service = self.command_service.as_ref().unwrap().clone();

    let logger_clone = self.logger.clone();

    let initial_state = self.state.clone();
    let initial_capture_state = self.vlm_capture_state.lock().await.clone();

    std::thread::spawn(move || {
      let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();

      rt.block_on(async {
        if let Err(e) = super::audio_processor::process_audio_stream(
          listening,
          app_handle.clone(),
          config,
          tts_service,
          stt_service,
          vlm_service,
          vlm_command_service,
          initial_state,
          initial_capture_state,
          command_service,
          logger_clone.clone(),
        )
        .await
        {
          eprintln!("VLM audio processing error: {}", e);
          logger_clone.error(&format!("VLM audio processing error: {}", e));
          let common_helper = CommonHelper::new(logger_clone.clone());
          common_helper.emit_user_error(
           &app_handle,
            "VLM voice recognition failed to start. If running in Docker/Windows, ensure audio devices are accessible (try --device /dev/snd or privileged mode). Otherwise, check your microphone and audio settings.",
          );
        }
      });
    });

    self.logger.success("VLM voice recognition started");

    Response::success(
      "VLM voice recognition started".to_string(),
      serde_json::Value::Null,
    )
  }

  pub async fn stop_recognition(&mut self) -> Response {
    self.logger.debug("Stopping VLM voice recognition");

    self.listening.store(false, Ordering::SeqCst);
    self.state = VlmVoiceState::VlmStandby;

    if let Some(tts_service) = &self.tts_service {
      let tts = tts_service.lock().await;
      tts.stop_speech().await;
      tts.set_app_audio_capture_active(false);
      tts.set_microphone_active(false);
    }

    if let Some(app_handle) = &self.app_handle {
      let _ = app_handle.emit(
        "VlmVoskStateChanged",
        serde_json::json!({"isListening": false}),
      );
    }

    self.logger.success("VLM voice recognition stopped");

    Response::success(
      "VLM voice recognition stopped".to_string(),
      serde_json::Value::Null,
    )
  }

  pub async fn handle_recognized_text(
    text: &str,
    config: &VoiceConfig,
    state: &mut VlmVoiceState,
    app_handle: &AppHandle,
    tts_service: &Arc<TokioMutex<TtsService>>,
    vlm_service: &Arc<TokioMutex<VlmService>>,
    vlm_command_service: &Arc<TokioMutex<VlmCommandService>>,
    vlmCaptureState: VlmCaptureState,
    command_service: &Arc<TokioMutex<CommandService>>,
    logger: &Logger,
  ) -> Result<(), String> {
    match state {
      VlmVoiceState::VlmStandby => {
        if VoiceCommon::check_wake_word(text, config) {
          *state = VlmVoiceState::VlmChat;
          let tts = tts_service.clone();
          tokio::spawn(async move {
            let ttsLocked = tts.lock().await;
            let _ = ttsLocked
              .play_audio_file("audio/switching_vlm_chat.wav")
              .await;
          });
          return Ok(());
        }
      }
      VlmVoiceState::VlmChat => {
        super::chat_handler::process_vlm_chat_mode(
          text,
          config,
          state,
          app_handle,
          tts_service,
          vlm_service,
          vlm_command_service,
          vlmCaptureState,
          command_service,
          logger,
        )
        .await?;
      }
    }

    Ok(())
  }
}
