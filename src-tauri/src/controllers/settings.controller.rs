/* std lib */
use std::sync::{Arc, Mutex};

/* models */
use crate::models::{response::Response, settings::SettingsModel};

/* services */
use crate::services::settings::SettingsService;

#[allow(non_snake_case)]
pub struct SettingsController {
  pub settingsService: Arc<Mutex<SettingsService>>,
}

impl SettingsController {
  #[allow(non_snake_case)]
  pub fn new(settingsService: Arc<Mutex<SettingsService>>) -> Self {
    Self { settingsService }
  }

  #[allow(non_snake_case)]
  pub fn loadSettings(&self) -> Response {
    let mut service = self.settingsService.lock().unwrap();
    service.loadSettings()
  }

  #[allow(non_snake_case)]
  pub fn saveSettings(&self, settings: SettingsModel) -> Response {
    let mut service = self.settingsService.lock().unwrap();
    service.saveSettings(settings)
  }

  #[allow(non_snake_case)]
  pub fn updateSetting(&self, key: String, value: String) -> Response {
    let mut service = self.settingsService.lock().unwrap();
    service.updateSetting(&key, &value)
  }
}
