/* sys lib */
use std::sync::Arc;
use tauri::{AppHandle, Emitter};
use tokio::sync::Mutex as TokioMutex;

/* models */
use crate::models::{
  response::{Response, Status},
  settings::SettingsModel,
};

/* services */
use crate::services::{ai::AiService, tts::TtsService, vlm::VlmService, voice::VoiceService};

/* handlers */
use crate::services::settings_handler::{build_settings_registry, HandlerServices};

/* helpers */
use crate::helpers::{debug_logger::Logger, file::FileHelper};

#[allow(non_snake_case)]
pub struct SettingsService {
  appHandle: AppHandle,
  voiceService: Arc<tokio::sync::Mutex<VoiceService>>,
  ttsService: Arc<TokioMutex<TtsService>>,
  aiService: Arc<TokioMutex<AiService>>,
  vlmService: Arc<TokioMutex<VlmService>>,
  sharedSettings: Arc<TokioMutex<SettingsModel>>,
  logger: Logger,
}

#[allow(non_snake_case)]
impl SettingsService {
  pub fn new(
    appHandle: AppHandle,
    voiceService: Arc<tokio::sync::Mutex<VoiceService>>,
    ttsService: Arc<TokioMutex<TtsService>>,
    aiService: Arc<TokioMutex<AiService>>,
    vlmService: Arc<TokioMutex<VlmService>>,
    sharedSettings: Arc<TokioMutex<SettingsModel>>,
    logger: Logger,
  ) -> Self {
    Self {
      appHandle,
      voiceService,
      ttsService,
      aiService,
      vlmService,
      sharedSettings,
      logger: logger,
    }
  }

  pub async fn loadSettings(&self) -> Response<SettingsModel> {
    self
      .logger
      .debug("Service: Starting to load settings from file system");

    let settings = FileHelper::loadSettingsFromFile(&self.appHandle).unwrap_or_default();

    self.logger.debug(&format!(
      "Service: Loaded settings from file with theme: {}",
      settings.currentTheme
    ));

    let mut sharedSettingsLock = self.sharedSettings.lock().await;
    *sharedSettingsLock = settings.clone();

    self.logger.success(&format!(
      "Service: Settings loaded successfully and stored in shared memory with theme: {}",
      settings.currentTheme
    ));

    let response = Response::success("Settings loaded successfully".to_string(), settings);
    let _ = self
      .appHandle
      .emit("ResponseNotification", response.clone());
    response
  }

  pub async fn saveSettings(&self, settings: SettingsModel) -> Response<()> {
    self.logger.debug(&format!(
      "Service: Starting to save settings with theme: {}",
      settings.currentTheme
    ));

    let currentSettings = {
      let guard = self.sharedSettings.lock().await;
      guard.clone()
    };

    match FileHelper::saveSettingsToFile(&self.appHandle, &settings) {
      Ok(()) => {
        self
          .logger
          .debug("Service: Settings saved to file system successfully");

        let mut sharedSettingsLock = self.sharedSettings.lock().await;
        *sharedSettingsLock = settings.clone();
        drop(sharedSettingsLock);

        self
          .logger
          .debug("Service: Updating services with new settings");

        self.updateServices(&settings, &currentSettings);

        self.logger.success(&format!(
          "Service: Settings saved successfully with theme: {} and all services updated",
          settings.currentTheme
        ));

        let _ = self.appHandle.emit("settings-changed", settings.clone());

        let response = Response::success("Settings saved successfully".to_string(), ());
        let _ = self
          .appHandle
          .emit("ResponseNotification", response.clone());
        response
      }
      Err(e) => {
        self.logger.error(&format!(
          "Service: Failed to save settings to file system: {}",
          e
        ));
        let response = Response::new(Status::Error, format!("Failed to save settings: {}", e), ());
        let _ = self
          .appHandle
          .emit("ResponseNotification", response.clone());
        response
      }
    }
  }

  pub fn updateServices(&self, settings: &SettingsModel, currentSettings: &SettingsModel) {
    let services = HandlerServices {
      voice_service: self.voiceService.clone(),
      tts_service: self.ttsService.clone(),
      ai_service: self.aiService.clone(),
      vlm_service: self.vlmService.clone(),
      app_handle: self.appHandle.clone(),
    };
    let registry = build_settings_registry(services, self.logger.clone());
    let keys = settings.getKeys();

    for key in &keys {
      let valueChanged = self.detect_change(key, settings, currentSettings);
      if valueChanged {
        self
          .logger
          .info(&format!("Service: Detected change in {} setting", key));
      }
      registry.handle(key, settings, currentSettings, self.logger.clone());
    }
  }

  fn detect_change(
    &self,
    key: &str,
    settings: &SettingsModel,
    currentSettings: &SettingsModel,
  ) -> bool {
    match key {
      "currentTheme" => settings.currentTheme != currentSettings.currentTheme,
      "selectedAI" => settings.selectedAI != currentSettings.selectedAI,
      "selectedVlm" => settings.selectedVlm != currentSettings.selectedVlm,
      "selectedTTS" => settings.selectedTTS != currentSettings.selectedTTS,
      "selectedSTT" => settings.selectedSTT != currentSettings.selectedSTT,
      "selectedVoiceLanguage" => {
        settings.selectedVoiceLanguage != currentSettings.selectedVoiceLanguage
      }
      "openAiApiKey" => settings.openAiApiKey != currentSettings.openAiApiKey,
      "googleGeminiApiKey" => settings.googleGeminiApiKey != currentSettings.googleGeminiApiKey,
      "anthropicApiKey" => settings.anthropicApiKey != currentSettings.anthropicApiKey,
      "grokApiKey" => settings.grokApiKey != currentSettings.grokApiKey,
      "deepseekApiKey" => settings.deepseekApiKey != currentSettings.deepseekApiKey,
      "qwenApiKey" => settings.qwenApiKey != currentSettings.qwenApiKey,
      "lmStudioAddress" => settings.lmStudioAddress != currentSettings.lmStudioAddress,
      "vlmLmStudioAddress" => settings.vlmLmStudioAddress != currentSettings.vlmLmStudioAddress,
      "ollamaAddress" => settings.ollamaAddress != currentSettings.ollamaAddress,
      "selectedOllamaModel" => settings.selectedOllamaModel != currentSettings.selectedOllamaModel,
      "localTtsAddress" => settings.localTtsAddress != currentSettings.localTtsAddress,
      "localSttModels" => settings.localSttModels != currentSettings.localSttModels,
      "wakeWord" => settings.wakeWord != currentSettings.wakeWord,
      "listeningTimeoutSeconds" => {
        settings.listeningTimeoutSeconds != currentSettings.listeningTimeoutSeconds
      }
      "listenToAppAudio" => settings.listenToAppAudio != currentSettings.listenToAppAudio,
      "debugWindowEnabled" => settings.debugWindowEnabled != currentSettings.debugWindowEnabled,
      _ => true,
    }
  }
}
