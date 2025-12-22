/* sys lib */
use cpal::traits::StreamTrait;
use cpal::traits::{DeviceTrait, HostTrait};
use cpal::SampleFormat;
use std::sync::{
  atomic::{AtomicBool, Ordering},
  Arc,
};
use tauri::{AppHandle, Emitter};
use tokio::sync::{mpsc, Mutex as TokioMutex};
use tokio::time::{Duration, Instant};

/* helpers */
use crate::helpers::{
  audio_loopback::AudioLoopbackCapture, common::CommonHelper, debug_logger::Logger,
};

/* voice helpers */
use crate::services::voice_helpers::{
  updateStateTimeout, AudioProcessor, ContinuousSpeechProcessor,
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
  tts::TtsService,
};

static AI_CANCEL_REQUESTED: AtomicBool = AtomicBool::new(false);

#[derive(Debug, Clone)]
pub enum VoiceState {
  Standby,
  WaitingCommand(Instant),
  Chat,
}

#[allow(non_snake_case)]
pub struct VoiceService {
  config: VoiceConfig,
  state: VoiceState,
  listening: Arc<AtomicBool>,
  appHandle: Option<AppHandle>,
  ttsService: Option<Arc<TokioMutex<TtsService>>>,
  aiService: Option<Arc<TokioMutex<AiService>>>,
  commandService: Option<Arc<TokioMutex<CommandService>>>,
  sttService: Option<Arc<TokioMutex<SttService>>>,
  audioProcessor: ContinuousSpeechProcessor,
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
      commandService: Some(commandService),
      sttService: Some(sttService),
      audioProcessor: ContinuousSpeechProcessor::new(16000, true),
      logger,
    }
  }

  #[allow(non_snake_case)]
  pub fn setServices(
    &mut self,
    appHandle: AppHandle,
    ttsService: Arc<TokioMutex<TtsService>>,
    aiService: Arc<TokioMutex<AiService>>,
  ) {
    self.appHandle = Some(appHandle);
    self.ttsService = Some(ttsService);
    self.aiService = Some(aiService);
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
      || self.commandService.is_none()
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
    let commandService = self.commandService.as_ref().unwrap().clone();
    let sttService = self.sttService.as_ref().unwrap().clone();

    let loggerClone = self.logger.clone();

    let initialState = self.state.clone();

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
          commandService,
          sttService,
          initialState,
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
    commandService: Arc<TokioMutex<CommandService>>,
    sttService: Arc<TokioMutex<SttService>>,
    initialState: VoiceState,
    listenToAppAudio: bool,
    logger: Logger,
  ) -> Result<(), String> {
    let loggerClone = logger.clone();

    let host = cpal::default_host();
    let device = match host.default_input_device() {
      Some(dev) => dev,
      None => {
        loggerClone.warn("No audio input device found - running in headless mode");
        // Return early or implement virtual audio handling
        return Ok(());
      }
    };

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
              &commandService,
              &listening,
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
                &commandService,
                &listening,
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

      updateStateTimeout(&mut state, &config, &appHandle)?;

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
    commandService: &Arc<TokioMutex<CommandService>>,
    listening: &Arc<AtomicBool>,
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
          ttsService,
          aiService,
          commandService,
          logger.clone(),
        )
        .await?;
      }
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
}
