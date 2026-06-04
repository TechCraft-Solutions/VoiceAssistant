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
  voice_helpers::{AudioProcessor, ContinuousSpeechProcessor},
};

/* helpers */
use crate::helpers::{common::CommonHelper, debug_logger::Logger};

#[derive(Debug, Clone)]
#[allow(non_snake_case)]
pub struct VlmCaptureState {
  pub windowId: Option<u32>,
  pub captureMode: CaptureMode,
}

#[derive(Debug, Clone)]
#[allow(non_snake_case)]
pub enum CaptureMode {
  EntireScreen,
  SpecificWindow,
}

#[derive(Debug, Clone)]
pub enum VlmVoiceState {
  VlmStandby,
  VlmChat,
}

#[allow(non_snake_case)]
pub struct VlmVoiceService {
  config: VoiceConfig,
  state: VlmVoiceState,
  listening: Arc<AtomicBool>,
  appHandle: Option<AppHandle>,
  ttsService: Option<Arc<TokioMutex<TtsService>>>,
  sttService: Option<Arc<TokioMutex<SttService>>>,
  vlmService: Option<Arc<TokioMutex<VlmService>>>,
  vlmCommandService: Option<Arc<TokioMutex<VlmCommandService>>>,
  commandService: Option<Arc<TokioMutex<CommandService>>>,
  vlmCaptureState: Arc<TokioMutex<VlmCaptureState>>,
  audioProcessor: ContinuousSpeechProcessor,
  logger: Logger,
}

#[allow(non_snake_case)]
impl VlmVoiceService {
  pub fn new(
    config: VoiceConfig,
    commandService: Arc<TokioMutex<CommandService>>,
    sttService: Arc<TokioMutex<SttService>>,
    logger: Logger,
  ) -> Self {
    Self {
      config,
      state: VlmVoiceState::VlmStandby,
      listening: Arc::new(AtomicBool::new(false)),
      appHandle: None,
      ttsService: None,
      sttService: Some(sttService),
      vlmService: None,
      vlmCommandService: None,
      commandService: Some(commandService),
      vlmCaptureState: Arc::new(TokioMutex::new(VlmCaptureState {
        windowId: None,
        captureMode: CaptureMode::EntireScreen,
      })),
      audioProcessor: ContinuousSpeechProcessor::newWithSource(16000, true, false),
      logger,
    }
  }

  pub fn setServices(
    &mut self,
    appHandle: AppHandle,
    ttsService: Arc<TokioMutex<TtsService>>,
    vlmService: Arc<TokioMutex<VlmService>>,
    vlmCommandService: Arc<TokioMutex<VlmCommandService>>,
  ) {
    self.appHandle = Some(appHandle);
    self.ttsService = Some(ttsService);
    self.vlmService = Some(vlmService);
    self.vlmCommandService = Some(vlmCommandService);
  }

  pub async fn setVlmCaptureState(&self, windowId: Option<u32>, captureMode: CaptureMode) {
    self.logger.debug(&format!(
      "VLM Voice Service: Setting VLM capture state, windowId: {:?}, captureMode: {:?}",
      windowId, captureMode
    ));

    let mut state = self.vlmCaptureState.lock().await;
    state.windowId = windowId;
    state.captureMode = captureMode;

    self.logger.success(&format!(
      "VLM Voice Service: VLM capture state set successfully, windowId: {:?}, mode: {:?}",
      state.windowId, state.captureMode
    ));
  }

  pub async fn getVlmCaptureState(&self) -> VlmCaptureState {
    self.vlmCaptureState.lock().await.clone()
  }

  pub fn setFromSettings(&mut self, settings: &SettingsModel) {
    self.logger.debug(&format!(
      "VLM Voice Service: Updating configuration from settings, selected language: {}, wake word: {}",
      settings.selectedVoiceLanguage, settings.wakeWord
    ));

    self.config.setFromSettings(settings);

    self.logger.success(&format!(
      "VLM Voice Service: Configuration updated successfully, new language: {}",
      settings.selectedVoiceLanguage
    ));
  }

  pub async fn startRecognition(&mut self) -> Response {
    self.logger.debug("Starting VLM voice recognition");

    if self.listening.load(Ordering::SeqCst) {
      self
        .logger
        .warn("Failed to start VLM voice recognition - already listening");

      return Response::error("Already listening".to_string());
    }

    if self.appHandle.is_none()
      || self.ttsService.is_none()
      || self.sttService.is_none()
      || self.vlmService.is_none()
      || self.vlmCommandService.is_none()
      || self.commandService.is_none()
    {
      self
        .logger
        .error("VLM voice recognition failed to start - services not initialized");

      return Response::error("Services not initialized".to_string());
    }

    self.listening.store(true, Ordering::SeqCst);
    self.audioProcessor.reset();

    VLM_VOICE_ENABLED.store(true, Ordering::SeqCst);

    if let Some(ttsService) = &self.ttsService {
      let tts = ttsService.lock().await;
      tts.setAppAudioCaptureActive(false);
      tts.setMicrophoneActive(true);

      let _ = tts.playAudioFile("audio/ready_vlm_commands.wav").await;
    }

    let _ = self.appHandle.as_ref().unwrap().emit(
      "VlmVoskStateChanged",
      serde_json::json!({"isListening": true}),
    );

    let listening = self.listening.clone();
    let appHandle = self.appHandle.as_ref().unwrap().clone();
    let config = self.config.clone();
    let ttsService = self.ttsService.as_ref().unwrap().clone();
    let sttService = self.sttService.as_ref().unwrap().clone();
    let vlmService = self.vlmService.as_ref().unwrap().clone();
    let vlmCommandService = self.vlmCommandService.as_ref().unwrap().clone();
    let commandService = self.commandService.as_ref().unwrap().clone();

    let loggerClone = self.logger.clone();

    let initialState = self.state.clone();
    let initialCaptureState = self.vlmCaptureState.lock().await.clone();

    std::thread::spawn(move || {
      let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();

      rt.block_on(async {
        if let Err(e) = super::audio_processor::process_audio_stream(
          listening,
          appHandle.clone(),
          config,
          ttsService,
          sttService,
          vlmService,
          vlmCommandService,
          initialState,
          initialCaptureState,
          commandService,
          loggerClone.clone(),
        )
        .await
        {
          eprintln!("VLM audio processing error: {}", e);
          loggerClone.error(&format!("VLM audio processing error: {}", e));

          CommonHelper::emitUserError(
            &appHandle,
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

  pub async fn stopRecognition(&mut self) -> Response {
    self.logger.debug("Stopping VLM voice recognition");

    self.listening.store(false, Ordering::SeqCst);
    self.state = VlmVoiceState::VlmStandby;

    if let Some(ttsService) = &self.ttsService {
      let tts = ttsService.lock().await;
      tts.stopSpeech().await;
      tts.setAppAudioCaptureActive(false);
      tts.setMicrophoneActive(false);
    }

    if let Some(appHandle) = &self.appHandle {
      let _ = appHandle.emit(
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

  pub async fn handleRecognizedText(
    text: &str,
    config: &VoiceConfig,
    state: &mut VlmVoiceState,
    appHandle: &AppHandle,
    ttsService: &Arc<TokioMutex<TtsService>>,
    vlmService: &Arc<TokioMutex<VlmService>>,
    vlmCommandService: &Arc<TokioMutex<VlmCommandService>>,
    vlmCaptureState: VlmCaptureState,
    commandService: &Arc<TokioMutex<CommandService>>,
    logger: &Logger,
  ) -> Result<(), String> {
    let textLower = text.to_lowercase();

    match state {
      VlmVoiceState::VlmStandby => {
        if textLower.contains(&config.wakeWord.to_lowercase()) {
          *state = VlmVoiceState::VlmChat;
          let tts = ttsService.clone();
          tokio::spawn(async move {
            let ttsLocked = tts.lock().await;
            let _ = ttsLocked
              .playAudioFile("audio/switching_vlm_chat.wav")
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
          appHandle,
          ttsService,
          vlmService,
          vlmCommandService,
          vlmCaptureState,
          commandService,
          logger,
        )
        .await?;
      }
    }

    Ok(())
  }
}
