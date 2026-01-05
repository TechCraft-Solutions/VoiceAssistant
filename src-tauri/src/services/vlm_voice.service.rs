/* sys lib */
use std::sync::{
  atomic::{AtomicBool, Ordering},
  Arc,
};
use tauri::{AppHandle, Emitter};
use tokio::sync::{mpsc::unbounded_channel, Mutex as TokioMutex};

/* helpers */
use crate::helpers::{
  audio_capture::{AudioCaptureHelper, AudioCaptureMode, AudioCaptureResult},
  common::CommonHelper,
  debug_logger::Logger,
};

/* models */
use crate::models::{
  response::Response, response::Status, settings::SettingsModel, voice_config::VoiceConfig,
};

/* services */
use crate::services::{
  command::CommandService,
  stt::SttService,
  tts::TtsService,
  vlm::VlmService,
  vlm_command::VlmCommandService,
  voice_helpers::{AudioProcessor, ContinuousSpeechProcessor},
};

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
        if let Err(e) = Self::processAudioStream(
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

  async fn processAudioStream(
    listening: Arc<AtomicBool>,
    appHandle: AppHandle,
    config: VoiceConfig,
    ttsService: Arc<TokioMutex<TtsService>>,
    sttService: Arc<TokioMutex<SttService>>,
    vlmService: Arc<TokioMutex<VlmService>>,
    vlmCommandService: Arc<TokioMutex<VlmCommandService>>,
    initialState: VlmVoiceState,
    vlmCaptureState: VlmCaptureState,
    commandService: Arc<TokioMutex<CommandService>>,
    logger: Logger,
  ) -> Result<(), String> {
    let loggerClone = logger.clone();

    let mut audioCapture = AudioCaptureHelper::new(loggerClone.clone());

    let (audioTx, mut audioRx) = unbounded_channel::<AudioCaptureResult>();

    audioCapture
      .startCapture(AudioCaptureMode::MicrophoneOnly, audioTx)
      .await
      .map_err(|e| format!("Failed to start audio capture: {}", e))?;

    loggerClone.debug("VLM audio recognition started");

    let mut state = initialState;
    let mut audioProcessor = ContinuousSpeechProcessor::newWithSource(16000, true, false);

    while listening.load(Ordering::SeqCst) {
      if let Ok(audioResult) = audioRx.try_recv() {
        let isCommandMode = matches!(state, VlmVoiceState::VlmStandby);
        audioProcessor.setMode(isCommandMode);

        if let Some(microphoneData) = audioResult.microphoneData {
          match audioProcessor.processAudioChunk(&microphoneData).await {
            Ok(Some(processedAudio)) => {
              let mut stt = sttService.lock().await;

              match stt.recognizeSpeech(&processedAudio).await {
                Ok(recognizedText) if !recognizedText.is_empty() => {
                  loggerClone.debug(&format!(
                    "VLM recognized from microphone: {}",
                    recognizedText
                  ));

                  Self::handleRecognizedText(
                    &recognizedText,
                    &config,
                    &mut state,
                    &appHandle,
                    &ttsService,
                    &vlmService,
                    &vlmCommandService,
                    vlmCaptureState.clone(),
                    &commandService,
                    &loggerClone,
                  )
                  .await?;
                }
                Ok(_) => {}
                Err(e) => {
                  if e != "STT service not initialized" {
                    loggerClone.error(&format!("STT recognition error on microphone: {}", e));
                  }
                }
              }
            }
            Ok(None) => {
              // No complete utterance yet, continue accumulating
            }
            Err(e) => {
              loggerClone.error(&format!("Audio processing error: {}", e));
            }
          }
        }
      }

      tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }

    audioCapture.stopCapture();
    loggerClone.debug("VLM audio processing stopped");

    Ok(())
  }

  async fn handleRecognizedText(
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
            let tts_locked = tts.lock().await;
            let _ = tts_locked
              .playAudioFile("audio/switching_vlm_chat.wav")
              .await;
          });
          return Ok(());
        }
      }
      VlmVoiceState::VlmChat => {
        Self::processVlmChatMode(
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

  async fn processVlmChatMode(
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
    let programmaticResult = Self::handleVlmChatProgrammaticCommands(
      text,
      config,
      state,
      appHandle,
      ttsService,
      commandService,
      logger,
    )
    .await?;

    if programmaticResult {
      return Ok(());
    }

    Self::processVlmChatQuery(
      text,
      vlmService,
      vlmCommandService,
      ttsService,
      vlmCaptureState,
      &logger,
    )
    .await
  }

  async fn handleVlmChatProgrammaticCommands(
    text: &str,
    config: &VoiceConfig,
    state: &mut VlmVoiceState,
    appHandle: &AppHandle,
    ttsService: &Arc<TokioMutex<TtsService>>,
    commandService: &Arc<TokioMutex<CommandService>>,
    logger: &Logger,
  ) -> Result<bool, String> {
    let commands = commandService.lock().await.getCommands();

    for command in commands {
      if command.isProgrammatic {
        for phrase in &command.triggerPhrases {
          if phrase.language == config.selectedLanguage
            && text.to_lowercase().contains(&phrase.phrase.to_lowercase())
          {
            match command.id.as_str() {
              "programmatic-stop-listening" => {
                logger.debug("Stopping VLM listening");
                *state = VlmVoiceState::VlmStandby;
                let _ = appHandle.emit(
                  "VlmVoskStateChanged",
                  serde_json::json!({"isListening": false}),
                );
                let ttsClone = ttsService.clone();
                tokio::spawn(async move {
                  if let Ok(tts) = ttsClone.try_lock() {
                    let _ = tts.playAudioFile("audio/stop_listening.wav").await;
                  }
                });
                return Ok(true);
              }
              "programmatic-switch-to-normal-mode" => {
                logger.debug("Switching to normal voice mode");
                *state = VlmVoiceState::VlmStandby;
                let _ = appHandle.emit("SwitchToNormalMode", serde_json::json!({}));
                let ttsClone = ttsService.clone();
                tokio::spawn(async move {
                  if let Ok(tts) = ttsClone.try_lock() {
                    let _ = tts.playAudioFile("audio/switching_chat.wav").await;
                  }
                });
                return Ok(true);
              }
              "programmatic-stop-speech" => {
                logger.debug("Stopping VLM speech");
                if let Ok(tts) = ttsService.try_lock() {
                  tts.stopSpeech().await;
                }
                return Ok(true);
              }
              "programmatic-exit-vlm-chat" => {
                logger.debug("Exiting VLM chat mode");
                *state = VlmVoiceState::VlmStandby;
                let ttsClone = ttsService.clone();
                tokio::spawn(async move {
                  if let Ok(tts) = ttsClone.try_lock() {
                    let _ = tts.playAudioFile("audio/exit_vlm_chat.wav").await;
                  }
                });
                return Ok(true);
              }
              "programmatic-stop" => {
                logger.debug("Stopping VLM completely");
                *state = VlmVoiceState::VlmStandby;
                return Ok(true);
              }
              _ => {
                logger.debug(&format!(
                  "Unhandled programmatic command in VLM chat: {}",
                  command.id
                ));
              }
            }
          }
        }
      }
    }

    Ok(false)
  }

  async fn processVlmChatQuery(
    text: &str,
    vlmService: &Arc<TokioMutex<VlmService>>,
    vlmCommandService: &Arc<TokioMutex<VlmCommandService>>,
    ttsService: &Arc<TokioMutex<TtsService>>,
    vlmCaptureState: VlmCaptureState,
    logger: &Logger,
  ) -> Result<(), String> {
    use crate::helpers::screenshot::ScreenshotHelper;

    let imageData = match vlmCaptureState.captureMode {
      CaptureMode::SpecificWindow => {
        ScreenshotHelper::captureWindow(vlmCaptureState.windowId).await?
      }
      CaptureMode::EntireScreen => ScreenshotHelper::captureScreen().await?,
    };

    logger.debug(&format!("Processing VLM chat query: '{}'", text));

    let vlmServiceClone = vlmService.clone();
    let vlmCommandServiceClone = vlmCommandService.clone();
    let ttsServiceClone = ttsService.clone();
    let userQuery = text.to_string();
    let imageData = imageData.clone();

    tokio::spawn(async move {
      let mut vlmLock = vlmServiceClone.lock().await;
      let response = vlmLock.generateWithImage(&userQuery, &imageData).await;

      match response.status {
        Status::Success => {
          let textResponse = response.data;
          let vlmCommandServiceLock = vlmCommandServiceClone.lock().await;
          let _ = vlmCommandServiceLock.executeCommand(&textResponse).await;

          let cleanedText = CommonHelper::cleanMarkdownForTts(&textResponse);
          let mut ttsLock = ttsServiceClone.lock().await;
          let _ = ttsLock.speak(&cleanedText, "text").await;
        }
        Status::Error => {
          eprintln!("VLM query failed: {}", response.message);
        }
        _ => {}
      }
    });

    Ok(())
  }
}
