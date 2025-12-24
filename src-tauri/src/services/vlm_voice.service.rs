/* sys lib */
use std::sync::{
  atomic::{AtomicBool, Ordering},
  Arc,
};
use tauri::{AppHandle, Emitter};
use tokio::sync::Mutex as TokioMutex;
use tokio::time::Instant;

/* helpers */
use crate::helpers::{common::CommonHelper, debug_logger::Logger, screenshot::ScreenshotHelper};

/* models */
use crate::models::{
  response::Response, response::Status, settings::SettingsModel, voice_config::VoiceConfig,
};

/* services */
use crate::services::{
  command::CommandExecutionContext, command::CommandService, tts::TtsService, vlm::VlmService,
  vlm_command::VlmCommandService,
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

#[allow(non_snake_case)]
impl VlmCaptureState {
  pub fn new() -> Self {
    Self {
      windowId: None,
      captureMode: CaptureMode::EntireScreen,
    }
  }
}

#[derive(Debug, Clone)]
pub enum VlmVoiceState {
  VlmStandby,
  VlmWaitingCommand(Instant),
  VlmProcessing,
  VlmChat,
}

#[allow(non_snake_case)]
pub struct VlmVoiceService {
  config: VoiceConfig,
  state: VlmVoiceState,
  listening: Arc<AtomicBool>,
  appHandle: Option<AppHandle>,
  ttsService: Option<Arc<TokioMutex<TtsService>>>,
  vlmService: Option<Arc<TokioMutex<VlmService>>>,
  commandService: Option<Arc<TokioMutex<CommandService>>>,
  vlmCommandService: Option<Arc<TokioMutex<VlmCommandService>>>,
  vlmCaptureState: Arc<TokioMutex<VlmCaptureState>>,
  logger: Logger,
}

impl VlmVoiceService {
  #[allow(non_snake_case)]
  pub fn new(
    config: VoiceConfig,
    commandService: Arc<TokioMutex<CommandService>>,
    logger: Logger,
  ) -> Self {
    Self {
      config,
      state: VlmVoiceState::VlmStandby,
      listening: Arc::new(AtomicBool::new(false)),
      appHandle: None,
      ttsService: None,
      vlmService: None,
      commandService: Some(commandService),
      vlmCommandService: None,
      vlmCaptureState: Arc::new(TokioMutex::new(VlmCaptureState::new())),
      logger,
    }
  }

  #[allow(non_snake_case)]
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

  #[allow(non_snake_case)]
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

  #[allow(non_snake_case)]
  pub async fn getVlmCaptureState(&self) -> VlmCaptureState {
    self.vlmCaptureState.lock().await.clone()
  }

  #[allow(non_snake_case)]
  pub async fn setVlmModeState(&mut self) {
    self
      .logger
      .debug("VLM Voice Service: Setting VLM mode state");

    self.state = VlmVoiceState::VlmStandby;

    self
      .logger
      .success("VLM Voice Service: VLM mode state set successfully");
  }

  #[allow(non_snake_case)]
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

  #[allow(non_snake_case)]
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
      || self.vlmService.is_none()
      || self.commandService.is_none()
      || self.vlmCommandService.is_none()
    {
      self
        .logger
        .error("VLM voice recognition failed to start - services not initialized");

      return Response::error("Services not initialized".to_string());
    }

    self.listening.store(true, Ordering::SeqCst);

    let _ = self.appHandle.as_ref().unwrap().emit(
      "VlmVoskStateChanged",
      serde_json::json!({"isListening": true}),
    );

    // For now, just return success. The actual processing would be handled elsewhere
    // or we could implement a similar processing loop

    self.logger.success("VLM voice recognition started");

    Response::success(
      "VLM voice recognition started".to_string(),
      serde_json::Value::Null,
    )
  }

  #[allow(non_snake_case)]
  pub async fn stopRecognition(&mut self) -> Response {
    self.logger.debug("Stopping VLM voice recognition");

    self.listening.store(false, Ordering::SeqCst);
    self.state = VlmVoiceState::VlmStandby;

    if let Some(ttsService) = &self.ttsService {
      let tts = ttsService.lock().await;
      tts.stopSpeech();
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

  #[allow(non_snake_case)]
  pub async fn handleRecognizedText(&mut self, text: &str) -> Result<(), String> {
    let textLower = text.to_lowercase();
    let vlmCaptureState = self.getVlmCaptureState().await;

    match self.state {
      VlmVoiceState::VlmStandby => {
        if textLower.contains(&self.config.wakeWord.to_lowercase()) {
          self.state = VlmVoiceState::VlmWaitingCommand(Instant::now());
          if let Some(ttsService) = &self.ttsService {
            ttsService
              .lock()
              .await
              .playAudioFile("audio/ready_vlm_commands.wav")
              .await?;
          }
        }
      }
      VlmVoiceState::VlmWaitingCommand(_) => {
        Self::processVlmCommandMode(
          text,
          &self.config,
          &mut self.state,
          &self.appHandle.as_ref().unwrap(),
          &self.ttsService.as_ref().unwrap(),
          &self.vlmService.as_ref().unwrap(),
          &self.vlmCommandService.as_ref().unwrap(),
          &self.commandService.as_ref().unwrap(),
          &self.listening,
          vlmCaptureState,
          self.logger.clone(),
        )
        .await?;
      }
      VlmVoiceState::VlmChat => {
        Self::processVlmChatMode(
          text,
          &self.config,
          &mut self.state,
          &self.appHandle.as_ref().unwrap(),
          &self.ttsService.as_ref().unwrap(),
          &self.vlmService.as_ref().unwrap(),
          &self.vlmCommandService.as_ref().unwrap(),
          &self.commandService.as_ref().unwrap(),
          vlmCaptureState,
        )
        .await?;
      }
      _ => {}
    }

    Ok(())
  }

  #[allow(non_snake_case)]
  async fn processVlmCommandMode(
    text: &str,
    config: &VoiceConfig,
    state: &mut VlmVoiceState,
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

    let context = CommandExecutionContext {
      appHandle: appHandle.clone(),
      language: config.selectedLanguage.clone(),
      voiceInput: text.to_string(),
    };

    let (programmaticCommands, regularCommands) = commandService
      .lock()
      .await
      .findCommandsByPhrases(text, &context);

    for command in programmaticCommands {
      Self::executeVlmProgrammaticCommand(
        command,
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
      Self::executeVlmRegularCommands(
        regularCommands,
        &context,
        vlmService,
        vlmCommandService,
        ttsService,
        vlmCaptureState,
        &loggerClone,
      )
      .await?;
    }

    Ok(())
  }

  #[allow(non_snake_case)]
  async fn executeVlmProgrammaticCommand(
    command: crate::models::command::Command,
    state: &mut VlmVoiceState,
    appHandle: &AppHandle,
    ttsService: &Arc<TokioMutex<TtsService>>,
    commandService: &Arc<TokioMutex<CommandService>>,
    listening: &Arc<AtomicBool>,
    context: &CommandExecutionContext,
    logger: &Logger,
  ) -> Result<(), String> {
    match command.id.as_str() {
      "programmatic-stop-listening" => {
        *state = VlmVoiceState::VlmStandby;
        listening.store(false, Ordering::SeqCst);
        let _ = appHandle.emit(
          "VlmVoskStateChanged",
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
        *state = VlmVoiceState::VlmChat;
        ttsService
          .lock()
          .await
          .playAudioFile("audio/switching_vlm_chat.wav")
          .await?;
        return Ok(());
      }
      "programmatic-switch-chat" => {
        *state = VlmVoiceState::VlmStandby;
        ttsService
          .lock()
          .await
          .playAudioFile("audio/switching_chat.wav")
          .await?;
        return Ok(());
      }
      "programmatic-stop-speech" => {
        ttsService.lock().await.stopSpeech();
        logger.debug("Speech stopped successfully");
        return Ok(());
      }
      "programmatic-switch-to-normal-mode" => {
        *state = VlmVoiceState::VlmStandby;
        ttsService
          .lock()
          .await
          .playAudioFile("audio/switching_chat.wav")
          .await?;
        return Ok(());
      }
      "programmatic-stop" => {
        *state = VlmVoiceState::VlmStandby;
        return Ok(());
      }
      _ => {
        let cmd_context = CommandExecutionContext {
          appHandle: context.appHandle.clone(),
          language: context.language.clone(),
          voiceInput: context.voiceInput.clone(),
        };
        if let Some(result) = commandService
          .lock()
          .await
          .executeSpecificCommand(&command, cmd_context)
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

  #[allow(non_snake_case)]
  async fn executeVlmRegularCommands(
    commands: Vec<crate::models::command::Command>,
    context: &CommandExecutionContext,
    vlmService: &Arc<TokioMutex<VlmService>>,
    vlmCommandService: &Arc<TokioMutex<VlmCommandService>>,
    ttsService: &Arc<TokioMutex<TtsService>>,
    vlmCaptureState: VlmCaptureState,
    logger: &Logger,
  ) -> Result<(), String> {
    let imageData = match vlmCaptureState.captureMode {
      CaptureMode::SpecificWindow => {
        ScreenshotHelper::captureWindow(vlmCaptureState.windowId).await?
      }
      CaptureMode::EntireScreen => ScreenshotHelper::captureScreen().await?,
    };

    for command in &commands {
      logger.debug(&format!("Processing VLM command: '{}'", command.name));
    }

    let vlmServiceClone = vlmService.clone();
    let vlmCommandServiceClone = vlmCommandService.clone();
    let ttsServiceClone = ttsService.clone();
    let userCommand = context.voiceInput.clone();
    let imageData = imageData.clone();

    tokio::spawn(async move {
      let mut vlmLock = vlmServiceClone.lock().await;
      let response = vlmLock.generateWithImage(&userCommand, &imageData).await;

      if let Response {
        status: Status::Success,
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
    Ok(())
  }

  #[allow(non_snake_case)]
  async fn processVlmChatMode(
    text: &str,
    config: &VoiceConfig,
    state: &mut VlmVoiceState,
    _appHandle: &AppHandle,
    ttsService: &Arc<TokioMutex<TtsService>>,
    vlmService: &Arc<TokioMutex<VlmService>>,
    vlmCommandService: &Arc<TokioMutex<VlmCommandService>>,
    commandService: &Arc<TokioMutex<CommandService>>,
    vlmCaptureState: VlmCaptureState,
  ) -> Result<(), String> {
    let commands = commandService.lock().await.getCommands();

    for command in commands {
      if command.isProgrammatic {
        for phrase in &command.triggerPhrases {
          if phrase.language == config.selectedLanguage
            && text.to_lowercase().contains(&phrase.phrase.to_lowercase())
          {
            match command.id.as_str() {
              "programmatic-exit-vlm-chat" => {
                *state = VlmVoiceState::VlmWaitingCommand(Instant::now());
                ttsService
                  .lock()
                  .await
                  .playAudioFile("audio/exit_vlm_chat.wav")
                  .await?;
                return Ok(());
              }
              "programmatic-stop-speech" => {
                ttsService.lock().await.stopSpeech();

                return Ok(());
              }
              "programmatic-stop" => {
                *state = VlmVoiceState::VlmStandby;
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

      if let Response {
        status: Status::Success,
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
  pub fn updateStateTimeout(&mut self, appHandle: &AppHandle) -> Result<(), String> {
    match &mut self.state {
      VlmVoiceState::VlmWaitingCommand(start) => {
        if start.elapsed() > std::time::Duration::from_secs(self.config.listeningTimeoutSeconds) {
          self.state = VlmVoiceState::VlmStandby;
          let _ = appHandle.emit("VlmCommandTimeout", serde_json::json!({}));
        }
      }
      _ => {}
    }
    Ok(())
  }
}
