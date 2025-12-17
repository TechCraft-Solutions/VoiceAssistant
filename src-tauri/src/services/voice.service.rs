/* sys lib */
use cpal::traits::StreamTrait;
use cpal::traits::{DeviceTrait, HostTrait};
use cpal::SampleFormat;
use std::sync::{
  atomic::{AtomicBool, Ordering},
  Arc,
};
use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::{mpsc, Mutex as TokioMutex};
use tokio::time::{Duration, Instant};

/* helpers */
use crate::helpers::{
  audio_loopback::AudioLoopbackCapture, common::CommonHelper, debug_logger::Logger,
  screenshot::ScreenshotHelper,
};

/* models */
use crate::models::{
  response::{Response, Status},
  settings::SettingsModel,
  voice_config::VoiceConfig,
};

/* services */
use crate::services::{
  ai::AiService, command::CommandExecutionContext, command::CommandService, stt::SttService,
  tts::TtsService, vlm::VlmService, vlm_command::VlmCommandService,
};

static AI_CANCEL_REQUESTED: AtomicBool = AtomicBool::new(false);

#[derive(Debug, Clone)]
pub enum VoiceState {
  Standby,
  WaitingCommand(tokio::time::Instant),
  Chat,
  VlmStandby,
  VlmWaitingCommand(tokio::time::Instant),
  VlmProcessing,
  VlmChat,
}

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

#[allow(non_snake_case)]
impl VlmCaptureState {
  pub fn new() -> Self {
    Self {
      windowId: None,
      captureMode: CaptureMode::EntireScreen,
    }
  }
}

#[async_trait::async_trait]
#[allow(non_snake_case)]
pub trait AudioProcessor: Send + Sync {
  async fn processAudioChunk(&mut self, audioData: &[i16]) -> Result<Option<Vec<i16>>, String>;
  fn reset(&mut self);
}

#[allow(non_snake_case)]
pub struct ContinuousSpeechProcessor {
  audioBuffer: Vec<i16>,
  silenceThreshold: f32,
  minAudioLength: usize,
  maxAudioLength: usize,
  silenceDuration: Duration,
  lastAudioTime: Instant,
  isCommandMode: bool,
}

impl ContinuousSpeechProcessor {
  #[allow(non_snake_case)]
  pub fn new(sampleRate: u32, isCommandMode: bool) -> Self {
    let (silenceDuration, maxAudioLength) = if isCommandMode {
      (Duration::from_millis(300), (sampleRate * 3) as usize)
    } else {
      (Duration::from_millis(800), (sampleRate * 10) as usize)
    };

    Self {
      audioBuffer: Vec::new(),
      silenceThreshold: 0.015,
      minAudioLength: (sampleRate / 4) as usize,
      maxAudioLength,
      silenceDuration,
      lastAudioTime: Instant::now(),
      isCommandMode,
    }
  }

  #[allow(non_snake_case)]
  pub fn setMode(&mut self, isCommandMode: bool) {
    if self.isCommandMode != isCommandMode {
      self.isCommandMode = isCommandMode;
      let sampleRate = 16000u32;

      let (silenceDuration, maxAudioLength) = if isCommandMode {
        (Duration::from_millis(300), (sampleRate * 3) as usize)
      } else {
        (Duration::from_millis(800), (sampleRate * 10) as usize)
      };

      self.silenceDuration = silenceDuration;
      self.maxAudioLength = maxAudioLength;
    }
  }

  #[allow(non_snake_case)]
  fn isSilent(&self, audioChunk: &[i16]) -> bool {
    let sumSquares: f64 = audioChunk.iter().map(|&s| (s as f64).powi(2)).sum();
    let rms = (sumSquares / audioChunk.len() as f64).sqrt();
    let normalizedRms = rms / i16::MAX as f64;
    normalizedRms < self.silenceThreshold as f64
  }

  #[allow(non_snake_case)]
  pub fn addAudioChunk(&mut self, audioChunk: &[i16]) -> Option<&[i16]> {
    let isCurrentChunkSilent = self.isSilent(audioChunk);

    if !isCurrentChunkSilent {
      self.lastAudioTime = Instant::now();
    }

    self.audioBuffer.extend_from_slice(audioChunk);

    if self.audioBuffer.len() >= self.minAudioLength
      && self.lastAudioTime.elapsed() >= self.silenceDuration
    {
      Some(&self.audioBuffer)
    } else if self.audioBuffer.len() >= self.maxAudioLength {
      Some(&self.audioBuffer)
    } else {
      None
    }
  }

  #[allow(non_snake_case)]
  pub fn clearBuffer(&mut self) {
    self.audioBuffer.clear();
    self.lastAudioTime = Instant::now();
  }
}

#[async_trait::async_trait]
impl AudioProcessor for ContinuousSpeechProcessor {
  #[allow(non_snake_case)]
  async fn processAudioChunk(&mut self, audioData: &[i16]) -> Result<Option<Vec<i16>>, String> {
    if let Some(processedAudio) = self.addAudioChunk(audioData) {
      let audioBuffer = processedAudio.to_vec();
      self.clearBuffer();
      Ok(Some(audioBuffer))
    } else {
      Ok(None)
    }
  }

  fn reset(&mut self) {
    self.clearBuffer();
  }
}

#[allow(non_snake_case)]
pub struct VoiceService {
  config: VoiceConfig,
  state: VoiceState,
  listening: Arc<AtomicBool>,
  appHandle: Option<AppHandle>,
  ttsService: Option<Arc<TokioMutex<TtsService>>>,
  aiService: Option<Arc<TokioMutex<AiService>>>,
  vlmService: Option<Arc<TokioMutex<VlmService>>>,
  commandService: Option<Arc<TokioMutex<CommandService>>>,
  vlmCommandService: Option<Arc<TokioMutex<VlmCommandService>>>,
  sttService: Option<Arc<TokioMutex<SttService>>>,
  audioProcessor: ContinuousSpeechProcessor,
  vlmCaptureState: Arc<TokioMutex<VlmCaptureState>>,
  logger: Logger,
}

impl VoiceService {
  #[allow(non_snake_case)]
  pub fn new(
    config: VoiceConfig,
    commandService: Arc<TokioMutex<CommandService>>,
    sttService: Arc<TokioMutex<SttService>>,
    logger: Logger,
  ) -> Self {
    Self {
      config,
      state: VoiceState::Standby,
      listening: Arc::new(AtomicBool::new(false)),
      appHandle: None,
      ttsService: None,
      aiService: None,
      vlmService: None,
      commandService: Some(commandService),
      vlmCommandService: None,
      sttService: Some(sttService),
      audioProcessor: ContinuousSpeechProcessor::new(16000, true),
      vlmCaptureState: Arc::new(TokioMutex::new(VlmCaptureState::new())),
      logger,
    }
  }

  #[allow(non_snake_case)]
  pub fn setServices(
    &mut self,
    appHandle: AppHandle,
    ttsService: Arc<TokioMutex<TtsService>>,
    aiService: Arc<TokioMutex<AiService>>,
    vlmService: Arc<TokioMutex<VlmService>>,
    vlmCommandService: Arc<TokioMutex<VlmCommandService>>,
  ) {
    self.appHandle = Some(appHandle);
    self.ttsService = Some(ttsService);
    self.aiService = Some(aiService);
    self.vlmService = Some(vlmService);
    self.vlmCommandService = Some(vlmCommandService);
  }

  #[allow(non_snake_case)]
  pub async fn setVlmCaptureState(&self, windowId: Option<u32>, captureMode: CaptureMode) {
    self.logger.debug(&format!(
      "Voice Service: Setting VLM capture state, windowId: {:?}, captureMode: {:?}",
      windowId, captureMode
    ));

    let mut state = self.vlmCaptureState.lock().await;
    state.windowId = windowId;
    state.captureMode = captureMode;

    self.logger.success(&format!(
      "Voice Service: VLM capture state set successfully, windowId: {:?}, mode: {:?}",
      state.windowId, state.captureMode
    ));
  }

  #[allow(non_snake_case)]
  pub async fn getVlmCaptureState(&self) -> VlmCaptureState {
    self.vlmCaptureState.lock().await.clone()
  }

  #[allow(non_snake_case)]
  pub async fn setVlmModeState(&mut self) {
    self.logger.debug("Voice Service: Setting VLM mode state");

    self.state = VoiceState::VlmStandby;

    self
      .logger
      .success("Voice Service: VLM mode state set successfully");
  }

  #[allow(non_snake_case)]
  pub fn setFromSettings(&mut self, settings: &SettingsModel) {
    self.logger.debug(&format!(
      "Voice Service: Updating configuration from settings, selected language: {}, wake word: {}",
      settings.selectedVoiceLanguage, settings.wakeWord
    ));

    self.config.setFromSettings(settings);

    self.logger.success(&format!(
      "Voice Service: Configuration updated successfully, new language: {}",
      settings.selectedVoiceLanguage
    ));
  }

  #[allow(non_snake_case)]
  pub async fn startRecognition(&mut self) -> Response {
    self.startRecognitionWithAudioMode(false).await
  }

  #[allow(non_snake_case)]
  pub async fn startRecognitionWithAudioMode(&mut self, listenToAppAudio: bool) -> Response {
    self.logger.debug(&format!(
      "Starting voice recognition with audio mode: {}",
      if listenToAppAudio {
        "microphone + application"
      } else {
        "microphone only"
      }
    ));

    if self.listening.load(Ordering::SeqCst) {
      self
        .logger
        .warn("Failed to start voice recognition - already listening");

      return Response::error("Already listening".to_string());
    }

    if self.appHandle.is_none()
      || self.ttsService.is_none()
      || self.aiService.is_none()
      || self.vlmService.is_none()
      || self.commandService.is_none()
      || self.vlmCommandService.is_none()
      || self.sttService.is_none()
    {
      self
        .logger
        .error("Voice recognition failed to start - services not initialized");

      return Response::error("Services not initialized".to_string());
    }

    AI_CANCEL_REQUESTED.store(false, Ordering::SeqCst);
    self.listening.store(true, Ordering::SeqCst);
    self.audioProcessor.reset();

    let _ = self
      .appHandle
      .as_ref()
      .unwrap()
      .emit("VoskStateChanged", serde_json::json!({"isListening": true}));

    let listening = self.listening.clone();
    let appHandle = self.appHandle.as_ref().unwrap().clone();
    let config = self.config.clone();
    let ttsService = self.ttsService.as_ref().unwrap().clone();
    let aiService = self.aiService.as_ref().unwrap().clone();
    let vlmService = self.vlmService.as_ref().unwrap().clone();
    let commandService = self.commandService.as_ref().unwrap().clone();
    let vlmCommandService = self.vlmCommandService.as_ref().unwrap().clone();
    let sttService = self.sttService.as_ref().unwrap().clone();

    let loggerClone = self.logger.clone();

    let initialState = self.state.clone();
    let vlmCaptureState = self.getVlmCaptureState().await;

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
          aiService,
          vlmService,
          commandService,
          vlmCommandService,
          sttService,
          initialState,
          vlmCaptureState,
          listenToAppAudio,
          loggerClone.clone(),
        )
        .await
        {
          eprintln!("Audio processing error: {}", e);
          loggerClone.error(&format!("Audio processing error: {}", e));

          CommonHelper::emitUserError(
            &appHandle,
            "Voice recognition failed to start. Please check your microphone and audio settings.",
          );
        }
      });
    });

    let audioMode = if listenToAppAudio {
      "microphone + application"
    } else {
      "microphone only"
    };

    self
      .logger
      .success(&format!("Voice recognition started ({} mode)", audioMode));

    Response::success(
      format!("Voice recognition started ({} mode)", audioMode),
      serde_json::Value::Null,
    )
  }

  #[allow(non_snake_case)]
  pub async fn stopRecognition(&mut self) -> Response {
    self.logger.debug("Stopping voice recognition");

    self.listening.store(false, Ordering::SeqCst);
    self.state = VoiceState::Standby;
    self.audioProcessor.reset();

    if let Some(ttsService) = &self.ttsService {
      let tts = ttsService.lock().await;
      tts.stopSpeech();
    }

    if let Some(appHandle) = &self.appHandle {
      let _ = appHandle.emit(
        "VoskStateChanged",
        serde_json::json!({"isListening": false}),
      );
    }

    self.logger.success("Voice recognition stopped");

    Response::success(
      "Voice recognition stopped".to_string(),
      serde_json::Value::Null,
    )
  }

  #[allow(non_snake_case)]
  async fn processAudioStream(
    listening: Arc<AtomicBool>,
    appHandle: AppHandle,
    config: VoiceConfig,
    ttsService: Arc<TokioMutex<TtsService>>,
    aiService: Arc<TokioMutex<AiService>>,
    vlmService: Arc<TokioMutex<VlmService>>,
    commandService: Arc<TokioMutex<CommandService>>,
    vlmCommandService: Arc<TokioMutex<VlmCommandService>>,
    sttService: Arc<TokioMutex<SttService>>,
    initialState: VoiceState,
    vlmCaptureState: VlmCaptureState,
    listenToAppAudio: bool,
    logger: Logger,
  ) -> Result<(), String> {
    let loggerClone = logger.clone();

    let host = cpal::default_host();
    let device = host.default_input_device().ok_or("No input device found")?;

    let supportedConfigs: Vec<_> = device
      .supported_input_configs()
      .map_err(|e| format!("Error querying audio configs: {}", e))?
      .collect();

    let (supportedConfig, actualSampleRate) = {
      let preferredRates = [16000, 44100, 48000];

      let mut result = None;
      for &rate in &preferredRates {
        if let Some(config) = supportedConfigs.iter().find(|c| {
          c.channels() == 1
            && c.min_sample_rate().0 <= rate
            && c.max_sample_rate().0 >= rate
            && matches!(
              c.sample_format(),
              SampleFormat::I16 | SampleFormat::F32 | SampleFormat::U16
            )
        }) {
          result = Some((config.clone(), rate));
          break;
        }
      }

      if result.is_none() {
        if let Some(config) = supportedConfigs.iter().find(|c| {
          c.channels() == 1
            && matches!(
              c.sample_format(),
              SampleFormat::I16 | SampleFormat::F32 | SampleFormat::U16
            )
        }) {
          result = Some((config.clone(), config.min_sample_rate().0));
        }
      }

      if let Some((config, rate)) = result {
        (config, rate)
      } else {
        return Err("No compatible audio config found".to_string());
      }
    };

    let audioConfig = cpal::StreamConfig {
      channels: supportedConfig.channels(),
      sample_rate: cpal::SampleRate(actualSampleRate),
      buffer_size: cpal::BufferSize::Default,
    };

    let (mainTx, mut mainRx) = tokio::sync::mpsc::channel::<Vec<i16>>(200);
    let isListening = listening.clone();

    let mut appAudioRxOpt = if listenToAppAudio {
      loggerClone.debug("Setting up application audio capture...");

      let (appTx, appRx) = mpsc::unbounded_channel::<Vec<i16>>();

      if let Ok(mut loopbackCapture) = AudioLoopbackCapture::new() {
        match loopbackCapture.startCapture(appTx) {
          Ok(_) => {
            loopbackCapture.startListening();
            loggerClone.debug("Application audio capture started");
            Some(appRx)
          }
          Err(e) => {
            loggerClone.error(&format!("Failed to start app audio capture: {}", e));
            None
          }
        }
      } else {
        loggerClone.error("Failed to create loopback capture");
        None
      }
    } else {
      None
    };

    let stream = match supportedConfig.sample_format() {
      SampleFormat::I16 => device
        .build_input_stream(
          &audioConfig,
          move |data: &[i16], _: &cpal::InputCallbackInfo| {
            if isListening.load(Ordering::SeqCst) {
              let _ = mainTx.try_send(data.to_vec());
            }
          },
          {
            let loggerCloneForClosure = loggerClone.clone();
            move |err| {
              loggerCloneForClosure.error(&format!("Audio stream error: {:?}", err));
            }
          },
          None,
        )
        .map_err(|e| format!("Failed to build I16 input stream: {}", e))?,
      SampleFormat::F32 => device
        .build_input_stream(
          &audioConfig,
          move |data: &[f32], _: &cpal::InputCallbackInfo| {
            if isListening.load(Ordering::SeqCst) {
              let dataI16: Vec<i16> = data.iter().map(|&s| (s * i16::MAX as f32) as i16).collect();
              let _ = mainTx.try_send(dataI16);
            }
          },
          {
            let loggerCloneForClosure = loggerClone.clone();
            move |err| {
              loggerCloneForClosure.error(&format!("Audio stream error: {:?}", err));
            }
          },
          None,
        )
        .map_err(|e| format!("Failed to build F32 input stream: {}", e))?,
      SampleFormat::U16 => device
        .build_input_stream(
          &audioConfig,
          move |data: &[u16], _: &cpal::InputCallbackInfo| {
            if isListening.load(Ordering::SeqCst) {
              let dataI16: Vec<i16> = data
                .iter()
                .map(|&s| (s as i16).wrapping_sub(i16::MIN))
                .collect();
              let _ = mainTx.try_send(dataI16);
            }
          },
          {
            let loggerCloneForClosure = loggerClone.clone();
            move |err| {
              loggerCloneForClosure.error(&format!("Audio stream error: {:?}", err));
            }
          },
          None,
        )
        .map_err(|e| format!("Failed to build U16 input stream: {}", e))?,
      _ => return Err("Unsupported sample format".to_string()),
    };

    stream
      .play()
      .map_err(|e| format!("Failed to start audio stream: {}", e))?;
    loggerClone.debug(&format!(
      "Audio recognition started on device: {:?}",
      device.name()
    ));

    let mut state = initialState;

    let mut audioProcessor = ContinuousSpeechProcessor::new(actualSampleRate, true);

    while listening.load(Ordering::SeqCst) {
      if let Ok(audioChunk) = mainRx.try_recv() {
        let mut stt = sttService.lock().await;

        let processedAudioChunk = if actualSampleRate != 16000 {
          Self::resampleAudioChunk(&audioChunk, actualSampleRate)
        } else {
          audioChunk.clone()
        };

        match stt.recognizeSpeech(&processedAudioChunk).await {
          Ok(recognizedText) if !recognizedText.is_empty() => {
            loggerClone.debug(&format!("Recognized from main input: {}", recognizedText));

            let isCommandMode =
              matches!(state, VoiceState::Standby | VoiceState::WaitingCommand(_));
            audioProcessor.setMode(isCommandMode);

            Self::handleRecognizedText(
              &recognizedText,
              &config,
              &mut state,
              &appHandle,
              &ttsService,
              &aiService,
              &vlmService,
              &commandService,
              &vlmCommandService,
              &listening,
              vlmCaptureState.clone(),
              loggerClone.clone(),
            )
            .await?;
          }
          Ok(_) => {}
          Err(e) => {
            if e != "STT service not initialized" {
              loggerClone.error(&format!("STT recognition error: {}", e));
            }
          }
        }
      }

      if let Some(ref mut appAudioRx) = appAudioRxOpt {
        if let Ok(audioChunk) = appAudioRx.try_recv() {
          let mut stt = sttService.lock().await;

          let processedAudioChunk = if actualSampleRate != 16000 {
            Self::resampleAudioChunk(&audioChunk, actualSampleRate)
          } else {
            audioChunk.clone()
          };

          match stt.recognizeSpeech(&processedAudioChunk).await {
            Ok(recognizedText) if !recognizedText.is_empty() => {
              loggerClone.debug(&format!("Recognized from app audio: {}", recognizedText));

              let isCommandMode =
                matches!(state, VoiceState::Standby | VoiceState::WaitingCommand(_));
              audioProcessor.setMode(isCommandMode);

              Self::handleRecognizedText(
                &recognizedText,
                &config,
                &mut state,
                &appHandle,
                &ttsService,
                &aiService,
                &vlmService,
                &commandService,
                &vlmCommandService,
                &listening,
                vlmCaptureState.clone(),
                loggerClone.clone(),
              )
              .await?;
            }
            Ok(_) => {}
            Err(e) => {
              if e != "STT service not initialized" {
                loggerClone.error(&format!("STT recognition error on app audio: {}", e));
              }
            }
          }
        }
      }

      Self::updateStateTimeout(&mut state, &config, &appHandle)?;

      if let Ok(tts) = ttsService.try_lock() {
        tts.cleanupFinishedProcesses();
      }

      tokio::time::sleep(Duration::from_millis(10)).await;
    }

    stream.pause().ok();
    loggerClone.debug("Audio recognition stopped");
    Ok(())
  }

  #[allow(non_snake_case)]
  fn resampleAudioChunk(audioData: &[i16], inputSampleRate: u32) -> Vec<i16> {
    if inputSampleRate == 16000 {
      return audioData.to_vec();
    }

    let inputLen = audioData.len();
    let outputLen = (inputLen as f64 * 16000.0 / inputSampleRate as f64) as usize;

    if outputLen == 0 {
      return vec![];
    }

    let mut resampled = Vec::with_capacity(outputLen);
    for i in 0..outputLen {
      let inputIdx = (i as f64 * inputSampleRate as f64 / 16000.0) as usize;
      if inputIdx < inputLen {
        resampled.push(audioData[inputIdx]);
      }
    }

    resampled
  }

  #[allow(non_snake_case)]
  async fn handleRecognizedText(
    text: &str,
    config: &VoiceConfig,
    state: &mut VoiceState,
    appHandle: &AppHandle,
    ttsService: &Arc<TokioMutex<TtsService>>,
    aiService: &Arc<TokioMutex<AiService>>,
    vlmService: &Arc<TokioMutex<VlmService>>,
    commandService: &Arc<TokioMutex<CommandService>>,
    vlmCommandService: &Arc<TokioMutex<VlmCommandService>>,
    listening: &Arc<AtomicBool>,
    vlmCaptureState: VlmCaptureState,
    logger: Logger,
  ) -> Result<(), String> {
    let textLower = text.to_lowercase();

    match state {
      VoiceState::Standby => {
        if textLower.contains(&config.wakeWord.to_lowercase()) {
          *state = VoiceState::WaitingCommand(Instant::now());
          ttsService
            .lock()
            .await
            .playAudioFile("audio/ready_commands.wav")
            .await?;
        }
      }
      VoiceState::WaitingCommand(_) => {
        Self::processCommandMode(
          text,
          &textLower,
          config,
          state,
          appHandle,
          ttsService,
          commandService,
          listening,
          logger.clone(),
        )
        .await?;
      }
      VoiceState::Chat => {
        Self::processChatMode(
          text,
          &textLower,
          config,
          state,
          appHandle,
          ttsService,
          aiService,
          commandService,
          logger.clone(),
        )
        .await?;
      }
      VoiceState::VlmStandby => {
        if textLower.contains(&config.wakeWord.to_lowercase()) {
          *state = VoiceState::VlmWaitingCommand(Instant::now());
          ttsService
            .lock()
            .await
            .playAudioFile("audio/ready_vlm_commands.wav")
            .await?;
        }
      }
      VoiceState::VlmWaitingCommand(_) => {
        Self::processVlmCommandMode(
          text,
          &textLower,
          config,
          state,
          appHandle,
          ttsService,
          vlmService,
          vlmCommandService,
          commandService,
          listening,
          vlmCaptureState,
          logger.clone(),
        )
        .await?;
      }
      VoiceState::VlmChat => {
        Self::processVlmChatMode(
          text,
          &textLower,
          config,
          state,
          appHandle,
          ttsService,
          vlmService,
          vlmCommandService,
          commandService,
          vlmCaptureState,
        )
        .await?;
      }
      _ => {}
    }

    Ok(())
  }

  #[allow(non_snake_case)]
  async fn processCommandMode(
    text: &str,
    textLower: &str,
    config: &VoiceConfig,
    state: &mut VoiceState,
    appHandle: &AppHandle,
    ttsService: &Arc<TokioMutex<TtsService>>,
    commandService: &Arc<TokioMutex<CommandService>>,
    listening: &Arc<AtomicBool>,
    logger: Logger,
  ) -> Result<(), String> {
    let loggerClone = logger.clone();
    let commands = commandService.lock().await.getCommands();

    let mut matchedCommands = Vec::new();
    let mut programmaticCommands = Vec::new();

    for command in commands {
      for phrase in &command.triggerPhrases {
        if phrase.language == config.selectedLanguage {
          let phraseLower = phrase.phrase.to_lowercase();
          let isMatch = if let Some(placeholderPos) = phrase.phrase.find("${message}") {
            let prefix = &phrase.phrase[..placeholderPos];
            let prefixLower = prefix.to_lowercase();
            textLower.starts_with(&prefixLower) && textLower.len() > prefixLower.len()
          } else {
            textLower.contains(&phraseLower)
          };

          if isMatch {
            if command.isProgrammatic {
              programmaticCommands.push(command.clone());
            } else {
              matchedCommands.push(command.clone());
            }
            break;
          }
        }
      }
    }

    for cmd in programmaticCommands {
      match cmd.id.as_str() {
        "programmatic-stop-listening" => {
          *state = VoiceState::Standby;
          listening.store(false, Ordering::SeqCst);
          let _ = appHandle.emit(
            "VoskStateChanged",
            serde_json::json!({"isListening": false}),
          );
          ttsService
            .lock()
            .await
            .playAudioFile("audio/stop_listening.wav")
            .await?;
          return Ok(());
        }
        "programmatic-switch-chat" => {
          *state = VoiceState::Chat;
          ttsService
            .lock()
            .await
            .playAudioFile("audio/switching_chat.wav")
            .await?;
          return Ok(());
        }
        "programmatic-stop-speech" => {
          ttsService.lock().await.stopSpeech();
          loggerClone.debug("Speech stopped successfully");
          return Ok(());
        }
        "programmatic-switch-to-vlm-mode" => {
          *state = VoiceState::VlmStandby;
          ttsService
            .lock()
            .await
            .playAudioFile("audio/switching_chat.wav")
            .await?;
          return Ok(());
        }
        "programmatic-switch-to-normal-mode" => {
          *state = VoiceState::Standby;
          ttsService
            .lock()
            .await
            .playAudioFile("audio/switching_chat.wav")
            .await?;
          return Ok(());
        }
        "programmatic-stop" => {
          *state = VoiceState::Standby;
          return Ok(());
        }
        _ => {
          let context = CommandExecutionContext {
            appHandle: appHandle.clone(),
            language: config.selectedLanguage.clone(),
            voiceInput: text.to_string(),
          };
          if let Some(result) = commandService
            .lock()
            .await
            .executeCommand(text, context)
            .await
          {
            loggerClone.debug(&format!(
              "Programmatic command executed: {}",
              result.message
            ));
          }
        }
      }
    }

    if !matchedCommands.is_empty() {
      let context = CommandExecutionContext {
        appHandle: appHandle.clone(),
        language: config.selectedLanguage.clone(),
        voiceInput: text.to_string(),
      };
      let _ = commandService
        .lock()
        .await
        .executeCommand(text, context)
        .await;
      ttsService
        .lock()
        .await
        .playAudioFile("audio/command_executed.wav")
        .await?;
    }

    Ok(())
  }

  #[allow(non_snake_case)]
  async fn processChatMode(
    text: &str,
    textLower: &str,
    config: &VoiceConfig,
    state: &mut VoiceState,
    appHandle: &AppHandle,
    ttsService: &Arc<TokioMutex<TtsService>>,
    aiService: &Arc<TokioMutex<AiService>>,
    commandService: &Arc<TokioMutex<CommandService>>,
    logger: Logger,
  ) -> Result<(), String> {
    let loggerClone = logger.clone();
    let commands = commandService.lock().await.getCommands();

    for command in commands {
      if command.isProgrammatic {
        for phrase in &command.triggerPhrases {
          if phrase.language == config.selectedLanguage {
            let phraseLower = phrase.phrase.to_lowercase();
            let isMatch = if let Some(placeholderPos) = phrase.phrase.find("${message}") {
              let prefix = &phrase.phrase[..placeholderPos];
              let prefixLower = prefix.to_lowercase();
              textLower.starts_with(&prefixLower) && textLower.len() > prefixLower.len()
            } else {
              textLower.contains(&phraseLower)
            };

            if isMatch {
              match command.id.as_str() {
                "programmatic-exit-chat" => {
                  *state = VoiceState::WaitingCommand(Instant::now());
                  ttsService
                    .lock()
                    .await
                    .playAudioFile("audio/exit_chat.wav")
                    .await?;
                  return Ok(());
                }
                "programmatic-stop-speech" => {
                  ttsService.lock().await.stopSpeech();
                  loggerClone.debug("Speech stopped successfully");
                  return Ok(());
                }
                "programmatic-stop-ai" => {
                  AI_CANCEL_REQUESTED.store(true, Ordering::SeqCst);
                  ttsService
                    .lock()
                    .await
                    .playAudioFile("audio/roger_that.wav")
                    .await?;
                  return Ok(());
                }
                "programmatic-stop" => {
                  *state = VoiceState::Standby;
                  return Ok(());
                }
                _ => {}
              }
              break;
            }
          }
        }
      }
    }

    AI_CANCEL_REQUESTED.store(false, Ordering::SeqCst);

    let aiServiceClone = aiService.clone();
    let ttsServiceClone = ttsService.clone();
    let userQuery = text.to_string();

    tokio::spawn(async move {
      let mut aiLock = aiServiceClone.lock().await;
      let response = aiLock.generateText(&userQuery).await;

      if !AI_CANCEL_REQUESTED.load(Ordering::SeqCst) {
        if let Response {
          status: Status::Success,
          data,
          ..
        } = response
        {
          if let Some(textResponse) = data.as_str() {
            let cleanedText = CommonHelper::cleanMarkdownForTts(textResponse);
            let mut ttsLock = ttsServiceClone.lock().await;
            let _ = ttsLock.speak(&cleanedText, "text").await;
          }
        }
      }
    });

    Ok(())
  }

  #[allow(non_snake_case)]
  async fn processVlmCommandMode(
    text: &str,
    textLower: &str,
    config: &VoiceConfig,
    state: &mut VoiceState,
    appHandle: &AppHandle,
    ttsService: &Arc<TokioMutex<TtsService>>,
    vlmService: &Arc<TokioMutex<VlmService>>,
    vlmCommandService: &Arc<TokioMutex<VlmCommandService>>,
    commandService: &Arc<TokioMutex<CommandService>>,
    listening: &Arc<AtomicBool>,
    vlmCaptureState: VlmCaptureState,
    logger: Logger,
  ) -> Result<(), String> {
    let loggerClone = logger.clone();
    let commands = commandService.lock().await.getCommands();

    let mut matchedCommands = Vec::new();
    let mut programmaticCommands = Vec::new();

    for command in commands {
      for phrase in &command.triggerPhrases {
        if phrase.language == config.selectedLanguage {
          let phraseLower = phrase.phrase.to_lowercase();
          let isMatch = if let Some(placeholderPos) = phrase.phrase.find("${message}") {
            let prefix = &phrase.phrase[..placeholderPos];
            let prefixLower = prefix.to_lowercase();
            textLower.starts_with(&prefixLower) && textLower.len() > prefixLower.len()
          } else {
            textLower.contains(&phraseLower)
          };

          if isMatch {
            if command.isProgrammatic {
              programmaticCommands.push(command.clone());
            } else {
              matchedCommands.push(command.clone());
            }
            break;
          }
        }
      }
    }

    for cmd in programmaticCommands {
      match cmd.id.as_str() {
        "programmatic-stop-listening" => {
          *state = VoiceState::VlmStandby;
          listening.store(false, Ordering::SeqCst);
          let _ = appHandle.emit(
            "VoskStateChanged",
            serde_json::json!({"isListening": false}),
          );
          ttsService
            .lock()
            .await
            .playAudioFile("audio/stop_listening.wav")
            .await?;
          return Ok(());
        }
        "programmatic-switch-vlm-chat" => {
          *state = VoiceState::VlmChat;
          ttsService
            .lock()
            .await
            .playAudioFile("audio/switching_vlm_chat.wav")
            .await?;
          return Ok(());
        }
        "programmatic-switch-chat" => {
          *state = VoiceState::Chat;
          ttsService
            .lock()
            .await
            .playAudioFile("audio/switching_chat.wav")
            .await?;
          return Ok(());
        }
        "programmatic-stop-speech" => {
          ttsService.lock().await.stopSpeech();
          loggerClone.debug("Speech stopped successfully");
          return Ok(());
        }
        "programmatic-switch-to-normal-mode" => {
          *state = VoiceState::Standby;
          ttsService
            .lock()
            .await
            .playAudioFile("audio/switching_chat.wav")
            .await?;
          return Ok(());
        }
        "programmatic-stop" => {
          *state = VoiceState::Standby;
          return Ok(());
        }
        _ => {
          let context = CommandExecutionContext {
            appHandle: appHandle.clone(),
            language: config.selectedLanguage.clone(),
            voiceInput: text.to_string(),
          };
          if let Some(result) = commandService
            .lock()
            .await
            .executeCommand(text, context)
            .await
          {
            loggerClone.debug(&format!(
              "Programmatic command executed: {}",
              result.message
            ));
          }
        }
      }
    }

    if !matchedCommands.is_empty() {
      let imageData = match vlmCaptureState.captureMode {
        CaptureMode::SpecificWindow => {
          ScreenshotHelper::captureWindow(vlmCaptureState.windowId).await?
        }
        CaptureMode::EntireScreen => ScreenshotHelper::captureScreen().await?,
      };

      let _context = CommandExecutionContext {
        appHandle: appHandle.clone(),
        language: config.selectedLanguage.clone(),
        voiceInput: text.to_string(),
      };

      let vlmServiceClone = vlmService.clone();
      let vlmCommandServiceClone = vlmCommandService.clone();
      let ttsServiceClone = ttsService.clone();
      let userCommand = text.to_string();
      let imageData = imageData.clone();

      tokio::spawn(async move {
        let mut vlmLock = vlmServiceClone.lock().await;
        let response = vlmLock.generateWithImage(&userCommand, &imageData).await;

        if let crate::models::response::Response {
          status: crate::models::response::Status::Success,
          data: textResponse,
          ..
        } = response
        {
          let vlmCommandServiceLock = vlmCommandServiceClone.lock().await;
          let _ = vlmCommandServiceLock.executeCommand(&textResponse).await;

          let cleanedText = CommonHelper::cleanMarkdownForTts(&textResponse);
          let mut ttsLock = ttsServiceClone.lock().await;
          let _ = ttsLock.speak(&cleanedText, "text").await;
        }
      });

      ttsService
        .lock()
        .await
        .playAudioFile("audio/command_executed.wav")
        .await?;
    }

    Ok(())
  }

  #[allow(non_snake_case)]
  async fn processVlmChatMode(
    text: &str,
    textLower: &str,
    config: &VoiceConfig,
    state: &mut VoiceState,
    appHandle: &AppHandle,
    ttsService: &Arc<TokioMutex<TtsService>>,
    vlmService: &Arc<TokioMutex<VlmService>>,
    vlmCommandService: &Arc<TokioMutex<VlmCommandService>>,
    commandService: &Arc<TokioMutex<CommandService>>,
    vlmCaptureState: VlmCaptureState,
  ) -> Result<(), String> {
    // Get the logger from app state for logging
    let logger = appHandle.try_state::<crate::helpers::debug_logger::Logger>();
    let commands = commandService.lock().await.getCommands();

    for command in commands {
      if command.isProgrammatic {
        for phrase in &command.triggerPhrases {
          if phrase.language == config.selectedLanguage
            && textLower.contains(&phrase.phrase.to_lowercase())
          {
            match command.id.as_str() {
              "programmatic-exit-vlm-chat" => {
                *state = VoiceState::VlmWaitingCommand(Instant::now());
                ttsService
                  .lock()
                  .await
                  .playAudioFile("audio/exit_vlm_chat.wav")
                  .await?;
                return Ok(());
              }
              "programmatic-stop-speech" => {
                ttsService.lock().await.stopSpeech();
                if let Some(ref loggerState) = logger {
                  loggerState.inner().debug("Speech stopped successfully");
                }
                return Ok(());
              }
              "programmatic-stop" => {
                *state = VoiceState::Standby;
                return Ok(());
              }
              _ => {}
            }
            break;
          }
        }
      }
    }

    let imageData = match vlmCaptureState.captureMode {
      CaptureMode::SpecificWindow => {
        ScreenshotHelper::captureWindow(vlmCaptureState.windowId).await?
      }
      CaptureMode::EntireScreen => ScreenshotHelper::captureScreen().await?,
    };

    let vlmServiceClone = vlmService.clone();
    let vlmCommandServiceClone = vlmCommandService.clone();
    let ttsServiceClone = ttsService.clone();
    let userQuery = text.to_string();
    let imageData = imageData.clone();

    tokio::spawn(async move {
      let mut vlmLock = vlmServiceClone.lock().await;
      let response = vlmLock.generateWithImage(&userQuery, &imageData).await;

      if let crate::models::response::Response {
        status: crate::models::response::Status::Success,
        data: textResponse,
        ..
      } = response
      {
        let vlmCommandServiceLock = vlmCommandServiceClone.lock().await;
        let _ = vlmCommandServiceLock.executeCommand(&textResponse).await;

        let cleanedText = CommonHelper::cleanMarkdownForTts(&textResponse);
        let mut ttsLock = ttsServiceClone.lock().await;
        let _ = ttsLock.speak(&cleanedText, "text").await;
      }
    });

    Ok(())
  }

  #[allow(non_snake_case)]
  fn updateStateTimeout(
    state: &mut VoiceState,
    config: &VoiceConfig,
    appHandle: &AppHandle,
  ) -> Result<(), String> {
    match state {
      VoiceState::WaitingCommand(start) => {
        if start.elapsed() > Duration::from_secs(config.listeningTimeoutSeconds) {
          *state = VoiceState::Standby;
          let _ = appHandle.emit("CommandTimeout", serde_json::json!({}));
        }
      }
      VoiceState::VlmWaitingCommand(start) => {
        if start.elapsed() > Duration::from_secs(config.listeningTimeoutSeconds) {
          *state = VoiceState::VlmStandby;
          let _ = appHandle.emit("VlmCommandTimeout", serde_json::json!({}));
        }
      }
      _ => {}
    }
    Ok(())
  }
}
