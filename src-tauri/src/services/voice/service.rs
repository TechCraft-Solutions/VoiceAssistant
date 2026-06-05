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

pub struct VoiceService {
  config: VoiceConfig,
  state: VoiceState,
  listening: Arc<AtomicBool>,
  app_handle: Option<AppHandle>,
  tts_service: Option<Arc<TokioMutex<TtsService>>>,
  ai_service: Option<Arc<TokioMutex<AiService>>>,
  command_service: Option<Arc<TokioMutex<CommandService>>>,
  search_service: Option<Arc<TokioMutex<SearchService>>>,
  stt_service: Option<Arc<TokioMutex<SttService>>>,
  audio_processor: ContinuousSpeechProcessor,
  logger: Logger,
}

impl VoiceService {
  pub fn new(
    config: VoiceConfig,
    command_service: Arc<TokioMutex<CommandService>>,
    stt_service: Arc<TokioMutex<SttService>>,
    logger: Logger,
  ) -> Self {
    Self {
      config,
      state: VoiceState::Standby,
      listening: Arc::new(AtomicBool::new(false)),
      app_handle: None,
      tts_service: None,
      ai_service: None,
      command_service: Some(command_service),
      search_service: None,
      stt_service: Some(stt_service),
      audio_processor: ContinuousSpeechProcessor::newWithModes(16000, false, true, false),
      logger,
    }
  }

  pub fn set_services(
    &mut self,
    app_handle: AppHandle,
    tts_service: Arc<TokioMutex<TtsService>>,
    ai_service: Arc<TokioMutex<AiService>>,
    search_service: Arc<TokioMutex<SearchService>>,
  ) {
    self.app_handle = Some(app_handle);
    self.tts_service = Some(tts_service);
    self.ai_service = Some(ai_service);
    self.search_service = Some(search_service);
  }

  pub fn getRandomAudioFile(audioFiles: &[&str]) -> String {
    let mut rng = rand::rng();
    let index = rng.random_range(0..audioFiles.len());
    format!("audio/{}", audioFiles[index])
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

    if let Some(ref stt) = self.stt_service {
      if let Ok(mut sttLock) = stt.try_lock() {
        sttLock.set_from_settings(settings);
      } else {
        let sttClone = Arc::clone(stt);
        let settingsClone = settings.clone();
        tokio::spawn(async move {
          let mut sttLock = sttClone.lock().await;
          sttLock.set_from_settings(&settingsClone);
        });
      }
    }

    self.logger.success(&format!(
      "Voice Service: Configuration updated successfully, new language: {}",
      settings.selected_voice_language
    ));
  }

  pub async fn start_recognition(
    &mut self,
    listen_to_app_audio: bool,
    microphone_enabled: bool,
  ) -> Response {
    let audio_mode = if microphone_enabled && listen_to_app_audio {
      "microphone + application"
    } else if microphone_enabled {
      "microphone only"
    } else if listen_to_app_audio {
      "application only"
    } else {
      "no audio sources"
    };

    self.logger.debug(&format!(
      "Starting voice recognition with audio mode: {}",
      audio_mode
    ));

    if self.listening.load(Ordering::SeqCst) {
      self
        .logger
        .warn("Failed to start voice recognition - already listening");

      return Response::error("Already listening".to_string());
    }

    if self.app_handle.is_none()
      || self.tts_service.is_none()
      || self.stt_service.is_none()
      || self.ai_service.is_none()
      || self.command_service.is_none()
    {
      self
        .logger
        .error("Voice recognition failed to start - services not initialized");

      return Response::error("Services not initialized".to_string());
    }

    self.listening.store(true, Ordering::SeqCst);
    self.audio_processor.reset();

    if let Some(tts_service) = &self.tts_service {
      let tts = tts_service.lock().await;
      tts.set_app_audio_capture_active(listen_to_app_audio);
      tts.set_microphone_active(microphone_enabled);
    }

    let _ = self
      .app_handle
      .as_ref()
      .unwrap()
      .emit("VoskStateChanged", serde_json::json!({"isListening": true}));

    let listening = self.listening.clone();
    let app_handle = self.app_handle.as_ref().unwrap().clone();
    let config = self.config.clone();
    let tts_service = self.tts_service.as_ref().unwrap().clone();
    let stt_service = self.stt_service.as_ref().unwrap().clone();
    let ai_service = self.ai_service.as_ref().unwrap().clone();
    let command_service = self.command_service.as_ref().unwrap().clone();
    let search_service = self.search_service.as_ref().unwrap().clone();
    let audioProcessor = self.audio_processor.clone();

    let logger_clone = self.logger.clone();

    let initial_state = self.state.clone();
    let targetDevice = self.config.tauri_stt_use_device.clone();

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
          ai_service,
          command_service,
          search_service,
          stt_service,
          initial_state,
          listen_to_app_audio,
          microphone_enabled,
          audioProcessor,
          logger_clone.clone(),
          targetDevice,
        )
        .await
        {
          eprintln!("Audio processing error: {}", e);
          logger_clone.error(&format!("Audio processing error: {}", e));

          CommonHelper::emit_user_error(
            &app_handle,
            "Voice recognition failed to start. If running in Docker/Windows, ensure audio devices are accessible (try --device /dev/snd or privileged mode). Otherwise, check your microphone and audio settings.",
          );
        }
      });
    });

    self
      .logger
      .success(&format!("Voice recognition started ({} mode)", audio_mode));

    Response::success(
      format!("Voice recognition started ({} mode)", audio_mode),
      serde_json::Value::Null,
    )
  }

  pub async fn stop_recognition(&mut self) -> Response {
    self.logger.debug("Stopping voice recognition");

    self.listening.store(false, Ordering::SeqCst);
    self.state = VoiceState::Standby;
    self.audio_processor.reset();

    if let Some(tts_service) = &self.tts_service {
      let tts = tts_service.lock().await;
      tts.stop_speech().await;
      tts.set_app_audio_capture_active(false);
      tts.set_microphone_active(false);
    }

    if let Some(app_handle) = &self.app_handle {
      let _ = app_handle.emit(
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
    app_handle: &AppHandle,
    tts_service: &Arc<TokioMutex<TtsService>>,
    ai_service: &Arc<TokioMutex<AiService>>,
    command_service: &Arc<TokioMutex<CommandService>>,
    search_service: &Arc<TokioMutex<SearchService>>,
    listening: &Arc<AtomicBool>,
    logger: Logger,
  ) -> Result<(), String> {
    let textLower = text.to_lowercase();

    match state {
      VoiceState::Standby => {
        if textLower.contains(&config.wake_word.to_lowercase()) {
          *state = VoiceState::WaitingCommand(Instant::now());
          let randomAudio = Self::getRandomAudioFile(&READY_AUDIO_FILES);
          tts_service
            .lock()
            .await
            .play_audio_file(&randomAudio)
            .await?;

          let wakeLower = config.wake_word.to_lowercase();
          let mut commandPart = textLower.clone();
          if let Some(pos) = commandPart.find(&wakeLower) {
            commandPart = commandPart[pos + wakeLower.len()..].trim().to_string();
          }
          if !commandPart.is_empty() {
            super::command_handler::process_command_mode(
              &commandPart,
              config,
              state,
              app_handle,
              tts_service,
              command_service,
              search_service,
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
          app_handle,
          tts_service,
          command_service,
          search_service,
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
          app_handle,
          tts_service,
          ai_service,
          command_service,
          search_service,
          listening,
          logger.clone(),
        )
        .await?;
      }
    }

    Ok(())
  }
}
