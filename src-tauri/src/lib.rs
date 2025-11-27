/* imports */
pub mod controllers;
pub mod helpers;
pub mod models;
pub mod routes;
pub mod services;
pub mod traits;

/* sys lib */
use std::collections::HashSet;
use std::sync::Arc;
use tauri::AppHandle;
use tauri::Manager;
use tokio::sync::Mutex as TokioMutex;

/* routes */
use routes::{
  command::{loadCommands, saveCommands},
  settings::{getOllamaAvailableModels, loadSettings, openFolderDialog, saveSettings},
  vlm::{listWindows, processVlmRequest, switchToVlmMode},
  voice::{startVoiceRecognition, stopVoiceRecognition},
};

/* controllers */
use crate::controllers::{
  command::CommandController, settings::SettingsController, voice::VoiceController,
};

/* helpers */
use crate::helpers::{
  common::CommonHelper,
  debug_logger::{closeDebugWindow, enableDebugWindow, Logger},
  file::FileHelper,
};

/* models */
use crate::models::{
  ai_config::AiConfig, settings::SettingsModel, stt_config::SttConfig, tts_config::TtsConfig,
  vlm_config::VlmConfig, voice_config::VoiceConfig,
};

/* services */
use crate::services::{
  ai::AiService, command::CommandService, settings::SettingsService, stt::SttService,
  tts::TtsService, vlm::VlmService, vlm_command::VlmCommandService, voice::VoiceService,
};

/* structs */
#[allow(non_snake_case)]
pub struct AppState {
  pub settingsController: Arc<TokioMutex<SettingsController>>,
  pub voiceController: Arc<TokioMutex<VoiceController>>,
  pub commandController: Arc<TokioMutex<CommandController>>,
  pub vlmService: Arc<TokioMutex<VlmService>>,
  pub logger: Logger,
  pub subwindows: Arc<TokioMutex<HashSet<String>>>,
  pub appHandle: Arc<TokioMutex<AppHandle>>,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
#[allow(non_snake_case)]
pub fn run() {
  tauri::Builder::default()
    .plugin(tauri_plugin_opener::init())
    .plugin(tauri_plugin_dialog::init())
    .setup(move |app| {
      let appHandle = app.handle().clone();

      let logger = Logger::new(appHandle.clone());

      let commandService = Arc::new(TokioMutex::new(CommandService::new(
        appHandle.clone(),
        logger.clone(),
      )));

      {
        let commandServiceClone = commandService.clone();
        let appHandleClone = appHandle.clone();
        let loggerClone = logger.clone();
        tauri::async_runtime::spawn(async move {
          let service = commandServiceClone.lock().await;
          if let Err(e) = service.initialize().await {
            loggerClone.error(&format!("Failed to initialize command service: {}", e));
            CommonHelper::emitUserError(
              &appHandleClone,
              "Failed to initialize voice commands. Some features may not work properly.",
            );
          }
        });
      }

      let initialSettings = match FileHelper::loadSettingsFromFile(&appHandle) {
        Ok(settings) => settings,
        Err(e) => {
          logger.error(&format!("Failed to load settings from file: {}", e));
          CommonHelper::emitUserError(
            &appHandle,
            "Unable to load your settings. Using default settings instead.",
          );
          SettingsModel::default()
        }
      };
      let initialSettingsClone = initialSettings.clone();
      let mut voiceConfig = VoiceConfig::default();
      voiceConfig.setFromSettings(&initialSettingsClone);
      let settings = Arc::new(TokioMutex::new(initialSettings));

      let ttsService = Arc::new(TokioMutex::new({
        let mut ttsService = TtsService::new(TtsConfig::default());
        ttsService.setLogger(logger.clone());
        ttsService
      }));

      let aiService = Arc::new(TokioMutex::new({
        let mut aiService = AiService::new(AiConfig::default());
        aiService.setLogger(logger.clone());
        aiService
      }));

      let vlmCommandService = Arc::new(TokioMutex::new({
        let mut vlmCommandService = VlmCommandService::new(Some(appHandle.clone()));
        vlmCommandService.setLogger(logger.clone());
        vlmCommandService
      }));

      let vlmService = Arc::new(TokioMutex::new({
        let mut vlmService = VlmService::new(VlmConfig::default());
        vlmService.setLogger(logger.clone());
        vlmService
      }));

      let sttService = Arc::new(TokioMutex::new({
        let mut sttService = SttService::new(SttConfig::default(), voiceConfig.clone());
        sttService.setLogger(logger.clone());
        sttService
      }));

      let mut voiceService = VoiceService::new(
        voiceConfig,
        commandService.clone(),
        sttService.clone(),
        logger.clone(),
      );
      voiceService.setFromSettings(&initialSettingsClone);
      voiceService.setServices(
        appHandle.clone(),
        ttsService.clone(),
        aiService.clone(),
        vlmService.clone(),
        vlmCommandService.clone(),
      );
      let voiceServiceArc = Arc::new(TokioMutex::new(voiceService));

      let voiceController = Arc::new(TokioMutex::new(VoiceController::new(
        voiceServiceArc.clone(),
        logger.clone(),
      )));

      let commandController = Arc::new(TokioMutex::new(CommandController::new(
        commandService.clone(),
        logger.clone(),
      )));

      let settingsService = Arc::new(SettingsService::new(
        appHandle.clone(),
        voiceServiceArc.clone(),
        ttsService.clone(),
        aiService.clone(),
        vlmService.clone(),
        settings.clone(),
        logger.clone(),
      ));

      {
        let settingsService = settingsService.clone();
        let initialSettingsClone = initialSettingsClone.clone();
        tauri::async_runtime::spawn(async move {
          settingsService.updateServices(&initialSettingsClone, &SettingsModel::default());
        });
      }

      let settingsController = Arc::new(TokioMutex::new(SettingsController::new(
        settingsService.clone(),
        aiService.clone(),
        logger.clone(),
      )));

      let subwindows = Arc::new(TokioMutex::new(HashSet::new()));
      let appHandleClone = appHandle.clone();

      let appState = AppState {
        settingsController,
        voiceController,
        commandController,
        vlmService,
        logger,
        subwindows: subwindows.clone(),
        appHandle: Arc::new(TokioMutex::new(appHandle.clone())),
      };

      app.manage(appState);

      if let Some(mainWindow) = app.get_webview_window("main") {
        let subwindowsClone = subwindows.clone();

        mainWindow.on_window_event(move |event| {
          if let tauri::WindowEvent::CloseRequested { .. } = event {
            let subwindowsClone = subwindowsClone.clone();
            let appHandleClone = appHandleClone.clone();

            tauri::async_runtime::spawn(async move {
              let subwindows = subwindowsClone.lock().await;
              for window_label in subwindows.iter() {
                if let Some(window) = appHandleClone.get_webview_window(window_label) {
                  let _ = window.close();
                }
              }
            });
          }
        });
      }

      Ok(())
    })
    .invoke_handler(tauri::generate_handler![
      startVoiceRecognition,
      stopVoiceRecognition,
      saveCommands,
      loadCommands,
      loadSettings,
      saveSettings,
      getOllamaAvailableModels,
      openFolderDialog,
      listWindows,
      processVlmRequest,
      switchToVlmMode,
      enableDebugWindow,
      closeDebugWindow,
    ])
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}
