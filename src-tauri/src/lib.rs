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
  character_window::{
    closeCharacterWindow, createCharacterWindow, getCharacterWindowPosition, hideCharacterWindow,
    isCharacterWindowOpen, setCharacterEmotion, setCharacterWindowPosition, showCharacterWindow,
    toggleCharacterWindow,
  },
  command::{loadCommands, saveCommands},
  debug_window::{closeDebugWindow, createDebugWindow, isDebugWindowOpen, toggleDebugWindow},
  settings::{getOllamaAvailableModels, loadSettings, openFolderDialog, saveSettings},
  vlm::{listWindows, processVlmRequest, switchToVlmMode},
  voice::{startVoiceRecognition, stopVoiceRecognition},
};

/* controllers */
use crate::controllers::{
  character_window::CharacterWindowController, command::CommandController,
  debug_window::DebugWindowController, settings::SettingsController, voice::VoiceController,
};

/* helpers */
use crate::helpers::{common::CommonHelper, debug_logger::Logger, file::FileHelper};

/* models */
use crate::models::{
  ai_config::AiConfig, response::Status, settings::SettingsModel, stt_config::SttConfig,
  tts_config::TtsConfig, vlm_config::VlmConfig, voice_config::VoiceConfig,
};

/* services */
use crate::services::{
  ai::AiService, character_window::CharacterWindowService, command::CommandService,
  debug_window::DebugWindowService, settings::SettingsService, stt::SttService, tts::TtsService,
  vlm::VlmService, vlm_command::VlmCommandService, voice::VoiceService,
};

/* structs */
#[allow(non_snake_case)]
pub struct AppState {
  pub settingsController: Arc<TokioMutex<SettingsController>>,
  pub voiceController: Arc<TokioMutex<VoiceController>>,
  pub commandController: Arc<TokioMutex<CommandController>>,
  pub debugWindowController: Arc<TokioMutex<DebugWindowController>>,
  pub characterWindowController: Arc<TokioMutex<CharacterWindowController>>,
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
        TtsService::new(TtsConfig::default(), logger.clone())
      }));

      let aiService = Arc::new(TokioMutex::new({
        AiService::new(AiConfig::default(), logger.clone())
      }));

      let vlmCommandService = Arc::new(TokioMutex::new({
        VlmCommandService::new(Some(appHandle.clone()), logger.clone())
      }));

      let vlmService = Arc::new(TokioMutex::new({
        VlmService::new(VlmConfig::default(), logger.clone())
      }));

      let sttService = Arc::new(TokioMutex::new({
        SttService::new(SttConfig::default(), voiceConfig.clone(), logger.clone())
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

      let debugWindowService = Arc::new(TokioMutex::new(DebugWindowService::new(
        appHandle.clone(),
        logger.clone(),
      )));

      let debugWindowController = Arc::new(TokioMutex::new(DebugWindowController::new(
        debugWindowService.clone(),
        logger.clone(),
      )));

      let characterWindowService = Arc::new(TokioMutex::new(CharacterWindowService::new(
        appHandle.clone(),
        logger.clone(),
      )));

      let characterWindowController = Arc::new(TokioMutex::new(CharacterWindowController::new(
        characterWindowService.clone(),
        logger.clone(),
      )));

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
        debugWindowController,
        characterWindowController,
        vlmService,
        logger,
        subwindows: subwindows.clone(),
        appHandle: Arc::new(TokioMutex::new(appHandle.clone())),
      };

      let appHandle = app.handle().clone();
      let settingsForInit = settings.clone();
      tauri::async_runtime::spawn(async move {
        let settingsGuard = settingsForInit.lock().await;
        if settingsGuard.showCharacterWindow {
          // Get the character window controller from the app state and manage the window
          let state = appHandle.state::<crate::AppState>();
          let controller = state.characterWindowController.lock().await;
          let result = controller.createCharacterWindow().await;
          if result.status == Status::Success {
            let showResult = controller.showCharacterWindow().await;
            if showResult.status != Status::Success {
              println!("Failed to show character window: {}", showResult.message);
            }
          } else {
            println!("Failed to create character window: {}", result.message);
          }
        }
      });

      app.manage(appState);

      if let Some(mainWindow) = app.get_webview_window("main") {
        let subwindowsClone = subwindows.clone();

        mainWindow.on_window_event(move |event| {
          if let tauri::WindowEvent::CloseRequested { .. } = event {
            let subwindowsClone = subwindowsClone.clone();
            let appHandleClone = appHandleClone.clone();

            tauri::async_runtime::spawn(async move {
              let subwindows = subwindowsClone.lock().await;
              for windowLabel in subwindows.iter() {
                if let Some(window) = appHandleClone.get_webview_window(windowLabel) {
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
      closeCharacterWindow,
      createCharacterWindow,
      getCharacterWindowPosition,
      setCharacterWindowPosition,
      showCharacterWindow,
      hideCharacterWindow,
      toggleCharacterWindow,
      isCharacterWindowOpen,
      setCharacterEmotion,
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
      createDebugWindow,
      closeDebugWindow,
      toggleDebugWindow,
      isDebugWindowOpen,
    ])
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}
