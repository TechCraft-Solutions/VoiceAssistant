/* sys lib */
use std::sync::{Arc, Mutex};
use tauri::Manager;
use tokio::sync::Mutex as TokioMutex;

/* imports */
pub mod controllers;
pub mod helpers;
pub mod models;
pub mod routes;
pub mod services;

/* routes */
use routes::{
  command::{loadCommands, saveCommands},
  settings::{loadSettings, saveSettings},
  tts::speakText,
  voice::{startVoiceRecognition, stopVoiceRecognition},
};

/* controllers */
use crate::controllers::{
  command::CommandController, settings::SettingsController, tts::TtsController,
  voice::VoiceController,
};

/* helpers */
use crate::helpers::file::FileHelper;

/* models */
use crate::models::{
  ai_config::AiConfig, settings::SettingsModel, tts_config::TtsConfig, voice_config::VoiceConfig,
};

/* services */
use crate::services::{
  ai::AiService, command::CommandService, settings::SettingsService, tts::TtsService,
  voice::VoiceService,
};

/* structs */
#[allow(non_snake_case)]
pub struct AppState {
  pub settingsController: Arc<TokioMutex<SettingsController>>,
  pub voiceController: Arc<TokioMutex<VoiceController>>,
  pub commandController: Arc<TokioMutex<CommandController>>,
  pub ttsController: Arc<TokioMutex<TtsController>>,
}

#[cfg_attr(mobile, tauri::mobileEntryPoint)]
#[allow(non_snake_case)]
pub fn run() {
  tauri::Builder::default()
    .setup(move |app| {
      let appHandle = app.handle().clone();
      let voiceConfig = VoiceConfig::default();

      let commandService = Arc::new(Mutex::new(CommandService::new(appHandle.clone())));

      let mut initialSettings = SettingsModel::default();
      if let Ok(loadedSettings) = FileHelper::loadSettingsFromFile(&appHandle) {
        initialSettings = loadedSettings;
      }
      let settings = Arc::new(Mutex::new(initialSettings.clone()));

      let ttsService = Arc::new(TokioMutex::new(TtsService::new(TtsConfig::default())));

      let aiService = Arc::new(TokioMutex::new(AiService::new(AiConfig::default())));

      let voiceService = VoiceService::new(
        &voiceConfig,
        commandService.clone(),
        ttsService.clone(),
        aiService.clone(),
        appHandle.clone(),
        settings.clone(),
      )
      .expect("Failed to initialize VoiceService");
      let voiceServiceArc = Arc::new(Mutex::new(voiceService));

      let voiceController = Arc::new(TokioMutex::new(VoiceController::new(
        voiceServiceArc.clone(),
      )));
      let commandController = Arc::new(TokioMutex::new(CommandController::new(
        commandService.clone(),
      )));
      let ttsController = Arc::new(TokioMutex::new(TtsController::new(ttsService.clone())));

      let settingsService = Arc::new(Mutex::new(SettingsService::new(
        appHandle.clone(),
        voiceServiceArc.clone(),
        ttsService.clone(),
        aiService.clone(),
        settings.clone(),
      )));

      settingsService
        .lock()
        .unwrap()
        .updateServices(&initialSettings);

      let settingsController = Arc::new(TokioMutex::new(SettingsController::new(
        settingsService.clone(),
      )));

      let appState = AppState {
        settingsController,
        voiceController,
        commandController,
        ttsController,
      };

      app.manage(appState);
      Ok(())
    })
    .invoke_handler(tauri::generate_handler![
      startVoiceRecognition,
      stopVoiceRecognition,
      saveCommands,
      loadCommands,
      speakText,
      loadSettings,
      saveSettings,
    ])
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}
