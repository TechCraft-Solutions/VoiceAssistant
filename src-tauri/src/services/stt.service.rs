/* models */
use crate::models::{
  settings::SettingsModel,
  stt_config::{SttConfig, SttProvider},
  voice_config::{Language, VoiceConfig},
};

/* traits */
use crate::traits::stt::SttServiceTrait;

#[allow(non_snake_case)]
pub struct SttService {
  config: SttConfig,
  voiceConfig: VoiceConfig,
  currentService: Option<Box<dyn SttServiceTrait>>,
}

impl SttService {
  #[allow(non_snake_case)]
  pub fn new(config: SttConfig, voiceConfig: VoiceConfig) -> Self {
    let mut service = SttService {
      config,
      voiceConfig,
      currentService: None,
    };

    let _ = service.initializeService();

    service
  }

  #[allow(non_snake_case)]
  fn initializeService(&mut self) -> Result<(), String> {
    let newService = match self.config.selectedProvider {
      SttProvider::Google => {
        if let Some(service) = self.config.getGoogleSttService() {
          Some(Box::new(service) as Box<dyn SttServiceTrait>)
        } else {
          None
        }
      }
      SttProvider::Local => {
        if let Some(service) = self.config.getLocalSttService(&self.voiceConfig) {
          Some(Box::new(service) as Box<dyn SttServiceTrait>)
        } else {
          if let Some(google_service) = self.config.getGoogleSttService() {
            println!("Local STT failed to initialize, falling back to Google STT");
            Some(Box::new(google_service) as Box<dyn SttServiceTrait>)
          } else {
            None
          }
        }
      }
    };

    if let Some(service) = newService {
      self.currentService = Some(service);
      println!(
        "STT service initialized for provider: {:?}, language: {:?}",
        self.config.selectedProvider, self.voiceConfig.selectedLanguage
      );
      Ok(())
    } else {
      Err("Failed to initialize STT service".to_string())
    }
  }

  #[allow(non_snake_case)]
  pub async fn recognizeSpeech(&mut self, audioBytes: &[i16]) -> Result<String, String> {
    if let Some(ref service) = self.currentService {
      let language = match self.voiceConfig.selectedLanguage {
        Language::English => "English",
        Language::Russian => "Russian",
      };
      service.recognizeSpeech(audioBytes, language).await
    } else {
      Err("STT service not initialized".to_string())
    }
  }

  #[allow(non_snake_case)]
  pub fn setFromSettings(&mut self, settings: &SettingsModel) {
    let oldProvider = self.config.selectedProvider.clone();
    let oldLanguage = self.voiceConfig.selectedLanguage.clone();

    self.config.setFromSettings(settings);

    if oldProvider != self.config.selectedProvider
      || oldLanguage != self.voiceConfig.selectedLanguage
    {
      let _ = self.initializeService();
      println!("STT service reinitialized due to settings change");
    }
  }
}
