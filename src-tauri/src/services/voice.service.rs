/* sys lib */
use lazy_static::lazy_static;
use rand::Rng;
use std::sync::{
  atomic::{AtomicBool, Ordering},
  Arc,
};
use tauri::{AppHandle, Emitter};
use tokio::sync::{mpsc::unbounded_channel, Mutex as TokioMutex};
use tokio::time::{Duration, Instant};

lazy_static! {
  pub static ref VoiceEnabled: Arc<AtomicBool> = Arc::new(AtomicBool::new(true));
}
/* helpers */
use crate::helpers::{
  audio_capture::{AudioCaptureHelper, AudioCaptureMode, AudioCaptureResult},
  common::CommonHelper,
  debug_logger::Logger,
};

/* models */
use crate::models::{
  command::Command,
  response::{Response, Status},
  settings::SettingsModel,
  voice_config::VoiceConfig,
};

/* services */
use crate::services::{
  ai::AiService,
  command::CommandExecutionContext,
  command::CommandService,
  search::SearchService,
  stt::SttService,
  tts::TtsService,
  voice_helpers::{updateStateTimeout, AudioProcessor, ContinuousSpeechProcessor},
};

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
  searchService: Option<Arc<TokioMutex<SearchService>>>,
  sttService: Option<Arc<TokioMutex<SttService>>>,
  audioProcessor: ContinuousSpeechProcessor,
  logger: Logger,
}

#[allow(non_snake_case)]
impl VoiceService {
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
      searchService: None,
      sttService: Some(sttService),
      audioProcessor: ContinuousSpeechProcessor::newWithModes(16000, false, true, false),
      logger,
    }
  }

  pub fn setServices(
    &mut self,
    appHandle: AppHandle,
    ttsService: Arc<TokioMutex<TtsService>>,
    aiService: Arc<TokioMutex<AiService>>,
    searchService: Arc<TokioMutex<SearchService>>,
  ) {
    self.appHandle = Some(appHandle);
    self.ttsService = Some(ttsService);
    self.aiService = Some(aiService);
    self.searchService = Some(searchService);
  }

  fn getRandomAudioFile(audioFiles: &[&str]) -> String {
    let mut rng = rand::rng();
    let index = rng.random_range(0..audioFiles.len());
    format!("audio/{}", audioFiles[index])
  }

  pub fn isListening(&self) -> bool {
    self.listening.load(Ordering::SeqCst)
  }

  pub fn setFromSettings(&mut self, settings: &SettingsModel) {
    self.logger.debug(&format!(
      "Voice Service: Updating configuration from settings, selected language: {}, wake word: {}",
      settings.selectedVoiceLanguage, settings.wakeWord
    ));

    self.config.setFromSettings(settings);

    if let Some(ref stt) = self.sttService {
      if let Ok(mut sttLock) = stt.try_lock() {
        sttLock.setFromSettings(settings);
      } else {
        let sttClone = Arc::clone(stt);
        let settingsClone = settings.clone();
        tokio::spawn(async move {
          let mut sttLock = sttClone.lock().await;
          sttLock.setFromSettings(&settingsClone);
        });
      }
    }

    self.logger.success(&format!(
      "Voice Service: Configuration updated successfully, new language: {}",
      settings.selectedVoiceLanguage
    ));
  }

  pub async fn startRecognition(
    &mut self,
    listenToAppAudio: bool,
    microphoneEnabled: bool,
  ) -> Response {
    let audioMode = if microphoneEnabled && listenToAppAudio {
      "microphone + application"
    } else if microphoneEnabled {
      "microphone only"
    } else if listenToAppAudio {
      "application only"
    } else {
      "no audio sources"
    };

    self.logger.debug(&format!(
      "Starting voice recognition with audio mode: {}",
      audioMode
    ));

    if self.listening.load(Ordering::SeqCst) {
      self
        .logger
        .warn("Failed to start voice recognition - already listening");

      return Response::error("Already listening".to_string());
    }

    if self.appHandle.is_none()
      || self.ttsService.is_none()
      || self.sttService.is_none()
      || self.aiService.is_none()
      || self.commandService.is_none()
    {
      self
        .logger
        .error("Voice recognition failed to start - services not initialized");

      return Response::error("Services not initialized".to_string());
    }

    self.listening.store(true, Ordering::SeqCst);
    self.audioProcessor.reset();

    if let Some(ttsService) = &self.ttsService {
      let tts = ttsService.lock().await;
      tts.setAppAudioCaptureActive(listenToAppAudio);
      tts.setMicrophoneActive(microphoneEnabled);
    }

    let _ = self
      .appHandle
      .as_ref()
      .unwrap()
      .emit("VoskStateChanged", serde_json::json!({"isListening": true}));

    let listening = self.listening.clone();
    let appHandle = self.appHandle.as_ref().unwrap().clone();
    let config = self.config.clone();
    let ttsService = self.ttsService.as_ref().unwrap().clone();
    let sttService = self.sttService.as_ref().unwrap().clone();
    let aiService = self.aiService.as_ref().unwrap().clone();
    let commandService = self.commandService.as_ref().unwrap().clone();
    let searchService = self.searchService.as_ref().unwrap().clone();
    let audioProcessor = self.audioProcessor.clone();

    let loggerClone = self.logger.clone();

    let initialState = self.state.clone();
    let targetDevice = self.config.tauriSttUseDevice.clone();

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
          searchService,
          sttService,
          initialState,
          listenToAppAudio,
          microphoneEnabled,
          audioProcessor,
          loggerClone.clone(),
          targetDevice,
        )
        .await
        {
          eprintln!("Audio processing error: {}", e);
          loggerClone.error(&format!("Audio processing error: {}", e));

          CommonHelper::emitUserError(
            &appHandle,
            "Voice recognition failed to start. If running in Docker/Windows, ensure audio devices are accessible (try --device /dev/snd or privileged mode). Otherwise, check your microphone and audio settings.",
          );
        }
      });
    });

    let audioMode = if microphoneEnabled && listenToAppAudio {
      "microphone + application"
    } else if microphoneEnabled {
      "microphone only"
    } else if listenToAppAudio {
      "application only"
    } else {
      "no audio sources"
    };

    self
      .logger
      .success(&format!("Voice recognition started ({} mode)", audioMode));

    Response::success(
      format!("Voice recognition started ({} mode)", audioMode),
      serde_json::Value::Null,
    )
  }

  pub async fn stopRecognition(&mut self) -> Response {
    self.logger.debug("Stopping voice recognition");

    self.listening.store(false, Ordering::SeqCst);
    self.state = VoiceState::Standby;
    self.audioProcessor.reset();

    if let Some(ttsService) = &self.ttsService {
      let tts = ttsService.lock().await;
      tts.stopSpeech().await;
      tts.setAppAudioCaptureActive(false);
      tts.setMicrophoneActive(false);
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

  async fn processAudioStream(
    listening: Arc<AtomicBool>,
    appHandle: AppHandle,
    config: VoiceConfig,
    ttsService: Arc<TokioMutex<TtsService>>,
    aiService: Arc<TokioMutex<AiService>>,
    commandService: Arc<TokioMutex<CommandService>>,
    searchService: Arc<TokioMutex<SearchService>>,
    sttService: Arc<TokioMutex<SttService>>,
    initialState: VoiceState,
    listenToAppAudio: bool,
    microphoneEnabled: bool,
    mut audioProcessor: ContinuousSpeechProcessor,
    logger: Logger,
    targetDevice: Option<String>,
  ) -> Result<(), String> {
    let loggerClone = logger.clone();

    let captureMode = if listenToAppAudio && microphoneEnabled {
      AudioCaptureMode::MicrophoneAndApplication
    } else if listenToAppAudio && !microphoneEnabled {
      AudioCaptureMode::ApplicationOnly
    } else if microphoneEnabled {
      AudioCaptureMode::MicrophoneOnly
    } else {
      return Err("No audio sources enabled".to_string());
    };

    let mut audioCapture = AudioCaptureHelper::new(loggerClone.clone());
    println!("🎵 VoiceService: System-wide audio capture enabled (no whitelist filtering)");

    let (audioTx, mut audioRx) = unbounded_channel::<AudioCaptureResult>();

    let isTauriStt = {
      let stt = sttService.lock().await;
      stt.getProviderName() == "Tauri STT"
    };

    if isTauriStt {
      loggerClone.debug("Tauri STT detected, skipping manual microphone capture in VoiceService");
      if listenToAppAudio {
        audioCapture
          .startCapture(AudioCaptureMode::ApplicationOnly, audioTx, None)
          .await
          .map_err(|e| format!("Failed to start application audio capture: {}", e))?;
      }

      let mut stt = sttService.lock().await;
      stt.start().await?;
    } else {
      audioCapture
        .startCapture(captureMode, audioTx, targetDevice)
        .await
        .map_err(|e| format!("Failed to start audio capture: {}", e))?;
    }

    loggerClone.debug("Audio recognition started");

    let mut state = initialState;
    let isApplicationOnly = listenToAppAudio && !microphoneEnabled;
    audioProcessor.setApplicationOnly(isApplicationOnly);
    audioProcessor.setModes(false, true);

    while listening.load(Ordering::SeqCst) {
      if let Ok(audioResult) = audioRx.try_recv() {
        let isCommandMode = matches!(state, VoiceState::WaitingCommand(_));
        let isWakeWordMode = matches!(state, VoiceState::Standby);
        audioProcessor.setModes(isCommandMode, isWakeWordMode);

        if let Some(microphoneData) = audioResult.microphoneData {
          match audioProcessor.processAudioChunk(&microphoneData).await {
            Ok(Some(processedAudio)) => {
              let mut stt = sttService.lock().await;

              match stt.recognizeSpeech(&processedAudio).await {
                Ok(recognizedText) if !recognizedText.is_empty() => {
                  loggerClone.debug(&format!("🎤 Microphone STT: {}", recognizedText));

                  Self::handleRecognizedText(
                    &recognizedText,
                    &config,
                    &mut state,
                    &appHandle,
                    &ttsService,
                    &aiService,
                    &commandService,
                    &searchService,
                    &listening,
                    loggerClone.clone(),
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

        if let Some(applicationData) = audioResult.applicationData {
          static AppAudioCounter: std::sync::atomic::AtomicU32 =
            std::sync::atomic::AtomicU32::new(0);
          let counter = AppAudioCounter.fetch_add(1, std::sync::atomic::Ordering::Relaxed);

          let hasAudio = applicationData
            .iter()
            .any(|&sample| (sample as i32).abs() > 1);
          let maxSample = applicationData
            .iter()
            .map(|&s| (s as i32).abs())
            .max()
            .unwrap_or(0);

          if counter % 500 == 0 {
            loggerClone.debug(&format!("🔊 Processing application audio data for speech recognition - samples: {}, hasAudio: {}, maxSample: {}", applicationData.len(), hasAudio, maxSample));
          }

          match audioProcessor.processAudioChunk(&applicationData).await {
            Ok(Some(processedAudio)) => {
              loggerClone.debug(&format!(
                "Processing application audio chunk: {} samples",
                processedAudio.len()
              ));
              let mut stt = sttService.lock().await;

              match stt.recognizeSpeech(&processedAudio).await {
                Ok(recognizedText) if !recognizedText.is_empty() => {
                  loggerClone.debug(&format!("🎙️ Application audio STT: '{}'", recognizedText));

                  Self::handleRecognizedText(
                    &recognizedText,
                    &config,
                    &mut state,
                    &appHandle,
                    &ttsService,
                    &aiService,
                    &commandService,
                    &searchService,
                    &listening,
                    loggerClone.clone(),
                  )
                  .await?;
                }
                Ok(_) => {
                  loggerClone.debug("STT returned empty result for application audio");
                }
                Err(e) => {
                  if e != "STT service not initialized" {
                    loggerClone.error(&format!("STT recognition error on application: {}", e));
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

      updateStateTimeout(&mut state, &config, &appHandle)?;

      tokio::time::sleep(Duration::from_millis(10)).await;
    }

    audioCapture.stopCapture();
    loggerClone.debug("Audio recognition stopped");

    Ok(())
  }

  async fn handleRecognizedText(
    text: &str,
    config: &VoiceConfig,
    state: &mut VoiceState,
    appHandle: &AppHandle,
    ttsService: &Arc<TokioMutex<TtsService>>,
    aiService: &Arc<TokioMutex<AiService>>,
    commandService: &Arc<TokioMutex<CommandService>>,
    searchService: &Arc<TokioMutex<SearchService>>,
    listening: &Arc<AtomicBool>,
    logger: Logger,
  ) -> Result<(), String> {
    let textLower = text.to_lowercase();

    match state {
      VoiceState::Standby => {
        if textLower.contains(&config.wakeWord.to_lowercase()) {
          *state = VoiceState::WaitingCommand(Instant::now());
          let readyAudioFiles = [
            "ready_commands.wav",
            "can_help.wav",
            "your_service.wav",
            "yes_sir.wav",
            "affirmative.wav",
          ];
          let randomAudio = Self::getRandomAudioFile(&readyAudioFiles);
          ttsService.lock().await.playAudioFile(&randomAudio).await?;

          let wakeLower = config.wakeWord.to_lowercase();
          let mut commandPart = textLower.clone();
          if let Some(pos) = commandPart.find(&wakeLower) {
            commandPart = commandPart[pos + wakeLower.len()..].trim().to_string();
          }
          if !commandPart.is_empty() {
            Self::processCommandMode(
              &commandPart,
              config,
              state,
              appHandle,
              ttsService,
              commandService,
              searchService,
              listening,
              logger.clone(),
            )
            .await?;
          }
        }
      }
      VoiceState::WaitingCommand(_) => {
        Self::processCommandMode(
          text,
          config,
          state,
          appHandle,
          ttsService,
          commandService,
          searchService,
          listening,
          logger.clone(),
        )
        .await?;
      }
      VoiceState::Chat => {
        Self::processChatMode(
          text,
          config,
          state,
          appHandle,
          ttsService,
          aiService,
          commandService,
          searchService,
          listening,
          logger.clone(),
        )
        .await?;
      }
    }

    Ok(())
  }

  async fn processCommandMode(
    text: &str,
    config: &VoiceConfig,
    state: &mut VoiceState,
    appHandle: &AppHandle,
    ttsService: &Arc<TokioMutex<TtsService>>,
    commandService: &Arc<TokioMutex<CommandService>>,
    searchService: &Arc<TokioMutex<SearchService>>,
    listening: &Arc<AtomicBool>,
    logger: Logger,
  ) -> Result<(), String> {
    let loggerClone = logger.clone();

    let context = CommandExecutionContext {
      appHandle: appHandle.clone(),
      language: config.selectedLanguage.clone(),
      voiceInput: text.to_string(),
    };

    let (programmaticCommands, regularCommands) = commandService
      .lock()
      .await
      .findCommandsByPhrases(text, &context);

    for command in &programmaticCommands {
      Self::executeProgrammaticCommand(
        command.clone(),
        state,
        appHandle,
        ttsService,
        commandService,
        listening,
        &context,
        &loggerClone,
      )
      .await?;
    }

    if !regularCommands.is_empty() {
      Self::executeRegularCommands(
        regularCommands.clone(),
        &context,
        commandService,
        ttsService,
        &loggerClone,
      )
      .await?;
    }

    if programmaticCommands.is_empty() && regularCommands.is_empty() {
      let textLower = text.to_lowercase();
      if textLower.starts_with("search ") || textLower.starts_with("find ") {
        let query = if textLower.starts_with("search ") {
          text[7..].trim()
        } else {
          text[5..].trim()
        };
        if !query.is_empty() {
          Self::processSearchMode(query, searchService, ttsService, &loggerClone).await?;
        }
      }
    }

    Ok(())
  }

  async fn executeProgrammaticCommand(
    command: Command,
    state: &mut VoiceState,
    appHandle: &AppHandle,
    ttsService: &Arc<TokioMutex<TtsService>>,
    commandService: &Arc<TokioMutex<CommandService>>,
    listening: &Arc<AtomicBool>,
    context: &CommandExecutionContext,
    logger: &Logger,
  ) -> Result<(), String> {
    match command.id.as_str() {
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
      "programmatic-exit-chat" => {
        if matches!(state, VoiceState::Chat) {
          *state = VoiceState::WaitingCommand(Instant::now());
          ttsService
            .lock()
            .await
            .playAudioFile("audio/exit_chat.wav")
            .await?;
        }
        return Ok(());
      }
      "programmatic-stop" => {
        *state = VoiceState::Standby;
        ttsService.lock().await.stopSpeech().await;
        VoiceEnabled.store(false, Ordering::SeqCst);
        ttsService
          .lock()
          .await
          .playAudioFile("audio/roger_that.wav")
          .await?;
        logger.debug("Speech and AI stopped successfully");
        return Ok(());
      }
      _ => {
        let cmdContext = CommandExecutionContext {
          appHandle: context.appHandle.clone(),
          language: context.language.clone(),
          voiceInput: context.voiceInput.clone(),
        };
        if let Some(result) = commandService
          .lock()
          .await
          .executeSpecificCommand(&command, cmdContext)
          .await
        {
          logger.debug(&format!(
            "Programmatic command executed: {}",
            result.message
          ));
        }
      }
    }
    Ok(())
  }

  async fn executeRegularCommands(
    commands: Vec<Command>,
    context: &CommandExecutionContext,
    commandService: &Arc<TokioMutex<CommandService>>,
    ttsService: &Arc<TokioMutex<TtsService>>,
    logger: &Logger,
  ) -> Result<(), String> {
    let results = commandService
      .lock()
      .await
      .executeMultipleCommands(&commands, context)
      .await;

    for (command, result) in commands.iter().zip(results.iter()) {
      logger.debug(&format!(
        "Executed command '{}': {}",
        command.name, result.message
      ));
    }

    ttsService
      .lock()
      .await
      .playAudioFile("audio/command_executed.wav")
      .await?;
    Ok(())
  }

  async fn processSearchMode(
    query: &str,
    searchService: &Arc<TokioMutex<SearchService>>,
    ttsService: &Arc<TokioMutex<TtsService>>,
    logger: &Logger,
  ) -> Result<(), String> {
    let search = searchService.lock().await;
    match search.search(query).await {
      Response {
        status: Status::Success,
        data,
        ..
      } => {
        if let Some(answer) = data.as_str() {
          logger.debug(&format!("Search result: {}", answer));
          let mut tts = ttsService.lock().await;
          let _ = tts.speak(answer, "text").await;
        }
      }
      Response { message, .. } => {
        logger.error(&format!("Search failed: {}", message));
      }
    }
    Ok(())
  }

  async fn processChatMode(
    text: &str,
    config: &VoiceConfig,
    state: &mut VoiceState,
    appHandle: &AppHandle,
    ttsService: &Arc<TokioMutex<TtsService>>,
    aiService: &Arc<TokioMutex<AiService>>,
    commandService: &Arc<TokioMutex<CommandService>>,
    _searchService: &Arc<TokioMutex<SearchService>>,
    listening: &Arc<AtomicBool>,
    logger: Logger,
  ) -> Result<(), String> {
    let loggerClone = logger.clone();

    let context = CommandExecutionContext {
      appHandle: appHandle.clone(),
      language: config.selectedLanguage.clone(),
      voiceInput: text.to_string(),
    };

    let (programmaticCommands, _) = commandService
      .lock()
      .await
      .findCommandsByPhrases(text, &context);

    for command in &programmaticCommands {
      Self::executeProgrammaticCommand(
        command.clone(),
        state,
        appHandle,
        ttsService,
        commandService,
        listening,
        &context,
        &loggerClone,
      )
      .await?;
    }

    let _ = appHandle.emit(
      "ChatMessage",
      serde_json::json!({"type": "request", "text": text}),
    );

    let aiServiceClone = aiService.clone();
    let ttsServiceClone = ttsService.clone();
    let appHandleClone = appHandle.clone();
    let userQuery = text.to_string();

    tokio::spawn(async move {
      let mut aiLock = aiServiceClone.lock().await;
      let response = aiLock.generateText(&userQuery).await;

      if let Response {
        status: Status::Success,
        data,
        ..
      } = response
      {
        if let Some(textResponse) = data.as_str() {
          let _ = appHandleClone.emit(
            "ChatMessage",
            serde_json::json!({"type": "response", "text": textResponse}),
          );

          if VoiceEnabled.load(Ordering::SeqCst) {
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
