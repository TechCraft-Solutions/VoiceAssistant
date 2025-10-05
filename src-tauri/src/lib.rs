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
  settings::{loadSettings, saveSettings, updateSetting},
  tts::speakText,
  voice::{startVoiceRecognition, stopVoiceRecognition},
};

/* controllers */
use crate::controllers::{
  command::CommandController, settings::SettingsController, tts::TtsController,
  voice::VoiceController,
};

/* helpers */
use crate::helpers::config_manager::ConfigManager;

/* models */
use crate::models::{settings::SettingsModel, tts_config::TtsConfig, voice_config::VoiceConfig};

/* services */
use crate::services::{
  command::CommandService, settings::SettingsService, tts::TtsService, voice::VoiceService,
};

/* structs */
#[allow(non_snake_case)]
pub struct AppState {
  pub settings: Arc<Mutex<SettingsModel>>,
  pub configManager: Arc<Mutex<ConfigManager>>,
  pub settingsController: Arc<TokioMutex<SettingsController>>,
  pub voiceController: Arc<TokioMutex<VoiceController>>,
  pub commandController: Arc<TokioMutex<CommandController>>,
  pub ttsController: Arc<TokioMutex<TtsController>>,
  pub settingsService: Arc<Mutex<SettingsService>>,
}

#[cfg_attr(mobile, tauri::mobileEntryPoint)]
#[allow(non_snake_case)]
pub fn run() {
  tauri::Builder::default()
    .setup(move |app| {
      let appHandle = app.handle().clone();
      let voiceConfig = VoiceConfig::default();

      let commandService = Arc::new(Mutex::new(CommandService::new(appHandle.clone())));
      let settings = Arc::new(Mutex::new(SettingsModel::default()));

      let ttsService = Arc::new(TokioMutex::new(TtsService::new(TtsConfig::default())));

      let voiceService = VoiceService::new(
        &voiceConfig,
        commandService.clone(),
        ttsService.clone(),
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
      let configManager = Arc::new(Mutex::new(ConfigManager::new(
        appHandle.clone(),
        voiceServiceArc.clone(),
        ttsService.clone(),
      )?));

      let settingsService = Arc::new(Mutex::new(SettingsService::new(
        configManager.clone(),
        voiceServiceArc.clone(),
      )));

      let settingsController = Arc::new(TokioMutex::new(SettingsController::new(
        settingsService.clone(),
      )));

      let appState = AppState {
        settings,
        configManager,
        settingsController,
        voiceController,
        commandController,
        ttsController,
        settingsService,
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
      updateSetting
    ])
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}
