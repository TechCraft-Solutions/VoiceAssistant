/* sys lib */
use std::sync::{Arc, Mutex as StdMutex};
use tauri::{async_runtime, AppHandle};
use tokio::sync::Mutex as TokioMutex;

/* helpers */
use crate::helpers::file::FileHelper;

/* models */
use crate::models::settings::SettingsModel;

/* services */
use crate::services::{tts::TtsService, voice::VoiceService};

#[allow(non_snake_case)]
pub struct ConfigManager {
  pub app: AppHandle,
  pub settings: StdMutex<SettingsModel>,
  pub voiceService: Arc<StdMutex<VoiceService>>,
  pub ttsService: Arc<TokioMutex<TtsService>>,
}

impl ConfigManager {
  #[allow(non_snake_case)]
  pub fn new(
    app: AppHandle,
    voiceService: Arc<StdMutex<VoiceService>>,
    ttsService: Arc<TokioMutex<TtsService>>,
  ) -> Result<Self, Box<dyn std::error::Error>> {
    let settings = FileHelper::loadSettingsFromFile(&app).unwrap_or_default();
    let mut instance = Self {
      app,
      settings: StdMutex::new(settings.clone()),
      voiceService,
      ttsService,
    };
    instance.updateServices();
    Ok(instance)
  }

  #[allow(non_snake_case)]
  pub fn updateSettings(
    &self,
    newSettings: SettingsModel,
  ) -> Result<(), Box<dyn std::error::Error>> {
    {
      *self.settings.lock().unwrap() = newSettings.clone();
    }
    FileHelper::saveSettingsToFile(&self.app, &newSettings)?;
    self.updateServices();
    Ok(())
  }

  #[allow(non_snake_case)]
  pub fn getSettings(&self) -> SettingsModel {
    self.settings.lock().unwrap().clone()
  }

  #[allow(non_snake_case)]
  fn updateServices(&self) {
    let settings = self.settings.lock().unwrap().clone();
    {
      let mut vr = self.voiceService.lock().unwrap();
      vr.setFromSettings(&settings);
    }
    {
      let ts = self.ttsService.clone();
      async_runtime::spawn(async move {
        let mut ts = ts.lock().await;
        ts.setFromSettings(&settings);
      });
    }
  }
}
