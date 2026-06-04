/* sys lib */
use lazy_static::lazy_static;
use rand::Rng;
use std::sync::{
  atomic::{AtomicBool, Ordering},
  Arc,
};
use tauri::{AppHandle, Emitter};
use tokio::sync::Mutex as TokioMutex;
use tokio::time::Instant;

lazy_static! {
  pub static ref VoiceEnabled: Arc<AtomicBool> = Arc::new(AtomicBool::new(true));
}
/* helpers */
use crate::helpers::{common::CommonHelper, debug_logger::Logger};

/* models */
use crate::models::{response::Response, settings::SettingsModel, voice_config::VoiceConfig};

/* services */
use crate::services::{
  ai::AiService,
  command::CommandService,
  search::SearchService,
  stt::SttService,
  tts::TtsService,
  voice_helpers::{AudioProcessor, ContinuousSpeechProcessor},
};

const READY_AUDIO_FILES: [&str; 5] = [
  "ready_commands.wav",
  "can_help.wav",
  "your_service.wav",
  "yes_sir.wav",
  "affirmative.wav",
];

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

  pub fn getRandomAudioFile(audioFiles: &[&str]) -> String {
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
        if let Err(e) = super::audio_processor::process_audio_stream(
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

  pub async fn handleRecognizedText(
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
          let randomAudio = Self::getRandomAudioFile(&READY_AUDIO_FILES);
          ttsService.lock().await.playAudioFile(&randomAudio).await?;

          let wakeLower = config.wakeWord.to_lowercase();
          let mut commandPart = textLower.clone();
          if let Some(pos) = commandPart.find(&wakeLower) {
            commandPart = commandPart[pos + wakeLower.len()..].trim().to_string();
          }
          if !commandPart.is_empty() {
            super::command_handler::process_command_mode(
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
        super::command_handler::process_command_mode(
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
        super::chat_handler::process_chat_mode(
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
}
