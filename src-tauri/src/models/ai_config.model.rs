use serde::{Deserialize, Serialize};

/* helpers */
use crate::constants::{DEFAULT_API_PORT, OLLAMA_API_PORT};
use crate::helpers::debug_logger::Logger;

/* models */
use crate::models::settings::SettingsModel;

/* services */
use crate::services::ai::generic_provider::{
  AnthropicSettings, DeepseekSettings, GenericAiProvider, GoogleGeminiSettings, GrokSettings,
  LmStudioSettings, OllamaSettings, OpenAiSettings, QwenSettings,
};

/* traits */
use crate::traits::ai::{AiServiceFactory, AiServiceTrait};

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "snake_case")]
pub struct ApiKeyConfig {
  pub api_key: String,
  pub provider_name: String,
}

macro_rules! generate_api_key_config {
  ($name:ident, $provider:expr) => {
    #[derive(Debug, Serialize, Deserialize, Clone)]
    #[serde(rename_all = "snake_case")]
    pub struct $name {
      pub api_key: String,
    }

    impl ApiKeyConfigTrait for $name {
      fn to_api_key_config(&self) -> ApiKeyConfig {
        ApiKeyConfig {
          api_key: self.api_key.clone(),
          provider_name: $provider.to_string(),
        }
      }
    }
  };
}

#[allow(dead_code)]
trait ApiKeyConfigTrait {
  fn to_api_key_config(&self) -> ApiKeyConfig;
}

generate_api_key_config!(GoogleGeminiConfig, "Google Gemini");
generate_api_key_config!(OpenAiConfig, "OpenAI");
generate_api_key_config!(AnthropicConfig, "Anthropic");
generate_api_key_config!(GrokConfig, "Grok");
generate_api_key_config!(DeepseekConfig, "Deepseek");
generate_api_key_config!(QwenConfig, "Qwen");

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "snake_case")]
pub struct LmStudioConfig {
  pub address: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "snake_case")]
pub struct OllamaConfig {
  pub address: String,
  pub model: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum AiProvider {
  GoogleGemini,
  OpenAI,
  Anthropic,
  Grok,
  Deepseek,
  Qwen,
  LmStudio,
  Ollama,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "snake_case")]
pub struct AiConfig {
  pub selected_provider: AiProvider,
  pub google_gemini_config: Option<GoogleGeminiConfig>,
  pub open_ai_config: Option<OpenAiConfig>,
  pub anthropic_config: Option<AnthropicConfig>,
  pub grok_config: Option<GrokConfig>,
  pub deepseek_config: Option<DeepseekConfig>,
  pub qwen_config: Option<QwenConfig>,
  pub lm_studio_config: Option<LmStudioConfig>,
  pub ollama_config: Option<OllamaConfig>,
}

impl Default for AiConfig {
  fn default() -> Self {
    AiConfig {
      selected_provider: AiProvider::GoogleGemini,
      google_gemini_config: Some(GoogleGeminiConfig {
        api_key: String::new(),
      }),
      open_ai_config: Some(OpenAiConfig {
        api_key: String::new(),
      }),
      anthropic_config: Some(AnthropicConfig {
        api_key: String::new(),
      }),
      grok_config: Some(GrokConfig {
        api_key: String::new(),
      }),
      deepseek_config: Some(DeepseekConfig {
        api_key: String::new(),
      }),
      qwen_config: Some(QwenConfig {
        api_key: String::new(),
      }),
      lm_studio_config: Some(LmStudioConfig {
        address: format!("http://127.0.0.1:{}", DEFAULT_API_PORT),
      }),
      ollama_config: Some(OllamaConfig {
        address: format!("http://127.0.0.1:{}", OLLAMA_API_PORT),
        model: "llama3:8b".to_string(),
      }),
    }
  }
}

impl AiConfig {
  pub fn set_from_settings(&mut self, settings: &SettingsModel) {
    let (
      selected_provider,
      google_gemini_config,
      open_ai_config,
      anthropic_config,
      grok_config,
      deepseek_config,
      qwen_config,
      lm_studio_config,
      ollama_config,
    ) = match settings.selected_ai.as_str() {
      "OpenAI GPT" => (
        AiProvider::OpenAI,
        self.google_gemini_config.clone(),
        if settings.open_ai_api_key.is_empty() {
          None
        } else {
          Some(OpenAiConfig {
            api_key: settings.open_ai_api_key.clone(),
          })
        },
        self.anthropic_config.clone(),
        self.grok_config.clone(),
        self.deepseek_config.clone(),
        self.qwen_config.clone(),
        self.lm_studio_config.clone(),
        self.ollama_config.clone(),
      ),
      "Google Gemini" => (
        AiProvider::GoogleGemini,
        if settings.google_gemini_api_key.is_empty() {
          None
        } else {
          Some(GoogleGeminiConfig {
            api_key: settings.google_gemini_api_key.clone(),
          })
        },
        self.open_ai_config.clone(),
        self.anthropic_config.clone(),
        self.grok_config.clone(),
        self.deepseek_config.clone(),
        self.qwen_config.clone(),
        self.lm_studio_config.clone(),
        self.ollama_config.clone(),
      ),
      "Anthropic Claude" => (
        AiProvider::Anthropic,
        self.google_gemini_config.clone(),
        self.open_ai_config.clone(),
        if settings.anthropic_api_key.is_empty() {
          None
        } else {
          Some(AnthropicConfig {
            api_key: settings.anthropic_api_key.clone(),
          })
        },
        self.grok_config.clone(),
        self.deepseek_config.clone(),
        self.qwen_config.clone(),
        self.lm_studio_config.clone(),
        self.ollama_config.clone(),
      ),
      "Grok" => (
        AiProvider::Grok,
        self.google_gemini_config.clone(),
        self.open_ai_config.clone(),
        self.anthropic_config.clone(),
        if settings.grok_api_key.is_empty() {
          None
        } else {
          Some(GrokConfig {
            api_key: settings.grok_api_key.clone(),
          })
        },
        self.deepseek_config.clone(),
        self.qwen_config.clone(),
        self.lm_studio_config.clone(),
        self.ollama_config.clone(),
      ),
      "Deepseek" => (
        AiProvider::Deepseek,
        self.google_gemini_config.clone(),
        self.open_ai_config.clone(),
        self.anthropic_config.clone(),
        self.grok_config.clone(),
        if settings.deepseek_api_key.is_empty() {
          None
        } else {
          Some(DeepseekConfig {
            api_key: settings.deepseek_api_key.clone(),
          })
        },
        self.qwen_config.clone(),
        self.lm_studio_config.clone(),
        self.ollama_config.clone(),
      ),
      "Qwen" => (
        AiProvider::Qwen,
        self.google_gemini_config.clone(),
        self.open_ai_config.clone(),
        self.anthropic_config.clone(),
        self.grok_config.clone(),
        self.deepseek_config.clone(),
        if settings.qwen_api_key.is_empty() {
          None
        } else {
          Some(QwenConfig {
            api_key: settings.qwen_api_key.clone(),
          })
        },
        self.lm_studio_config.clone(),
        self.ollama_config.clone(),
      ),
      "LM Studio" => (
        AiProvider::LmStudio,
        self.google_gemini_config.clone(),
        self.open_ai_config.clone(),
        self.anthropic_config.clone(),
        self.grok_config.clone(),
        self.deepseek_config.clone(),
        self.qwen_config.clone(),
        if settings.lm_studio_address.is_empty() {
          None
        } else {
          Some(LmStudioConfig {
            address: settings.lm_studio_address.clone(),
          })
        },
        self.ollama_config.clone(),
      ),
      "Ollama" => (
        AiProvider::Ollama,
        self.google_gemini_config.clone(),
        self.open_ai_config.clone(),
        self.anthropic_config.clone(),
        self.grok_config.clone(),
        self.deepseek_config.clone(),
        self.qwen_config.clone(),
        self.lm_studio_config.clone(),
        if settings.ollama_address.is_empty() {
          None
        } else {
          Some(OllamaConfig {
            address: settings.ollama_address.clone(),
            model: settings.selected_ollama_model.clone(),
          })
        },
      ),
      _ => (
        AiProvider::GoogleGemini,
        if settings.google_gemini_api_key.is_empty() {
          None
        } else {
          Some(GoogleGeminiConfig {
            api_key: settings.google_gemini_api_key.clone(),
          })
        },
        self.open_ai_config.clone(),
        self.anthropic_config.clone(),
        self.grok_config.clone(),
        self.deepseek_config.clone(),
        self.qwen_config.clone(),
        self.lm_studio_config.clone(),
        self.ollama_config.clone(),
      ),
    };

    self.selected_provider = selected_provider;
    self.google_gemini_config = google_gemini_config;
    self.open_ai_config = open_ai_config;
    self.anthropic_config = anthropic_config;
    self.grok_config = grok_config;
    self.deepseek_config = deepseek_config;
    self.qwen_config = qwen_config;
    self.lm_studio_config = lm_studio_config;
    self.ollama_config = ollama_config;
  }

  pub fn get_google_gemini_service(&self, logger: Logger) -> Option<Box<dyn AiServiceTrait>> {
    self.google_gemini_config.as_ref().map(|config| {
      Box::new(GenericAiProvider::new(
        GoogleGeminiSettings {
          api_key: config.api_key.clone(),
        },
        logger,
      )) as Box<dyn AiServiceTrait>
    })
  }

  pub fn get_open_ai_service(&self, logger: Logger) -> Option<Box<dyn AiServiceTrait>> {
    self.open_ai_config.as_ref().map(|config| {
      Box::new(GenericAiProvider::new(
        OpenAiSettings {
          api_key: config.api_key.clone(),
        },
        logger,
      )) as Box<dyn AiServiceTrait>
    })
  }

  pub fn get_anthropic_service(&self, logger: Logger) -> Option<Box<dyn AiServiceTrait>> {
    self.anthropic_config.as_ref().map(|config| {
      Box::new(GenericAiProvider::new(
        AnthropicSettings {
          api_key: config.api_key.clone(),
        },
        logger,
      )) as Box<dyn AiServiceTrait>
    })
  }

  pub fn get_grok_service(&self, logger: Logger) -> Option<Box<dyn AiServiceTrait>> {
    self.grok_config.as_ref().map(|config| {
      Box::new(GenericAiProvider::new(
        GrokSettings {
          api_key: config.api_key.clone(),
        },
        logger,
      )) as Box<dyn AiServiceTrait>
    })
  }

  pub fn get_deepseek_service(&self, logger: Logger) -> Option<Box<dyn AiServiceTrait>> {
    self.deepseek_config.as_ref().map(|config| {
      Box::new(GenericAiProvider::new(
        DeepseekSettings {
          api_key: config.api_key.clone(),
        },
        logger,
      )) as Box<dyn AiServiceTrait>
    })
  }

  pub fn get_qwen_service(&self, logger: Logger) -> Option<Box<dyn AiServiceTrait>> {
    self.qwen_config.as_ref().map(|config| {
      Box::new(GenericAiProvider::new(
        QwenSettings {
          api_key: config.api_key.clone(),
        },
        logger,
      )) as Box<dyn AiServiceTrait>
    })
  }

  pub fn get_lm_studio_service(&self, logger: Logger) -> Option<Box<dyn AiServiceTrait>> {
    self.lm_studio_config.as_ref().map(|config| {
      Box::new(GenericAiProvider::new(
        LmStudioSettings {
          address: config.address.clone(),
        },
        logger,
      )) as Box<dyn AiServiceTrait>
    })
  }

  pub fn get_ollama_service(&self, logger: Logger) -> Option<Box<dyn AiServiceTrait>> {
    self.ollama_config.as_ref().map(|config| {
      Box::new(GenericAiProvider::new(
        OllamaSettings {
          address: config.address.clone(),
          model: config.model.clone(),
        },
        logger,
      )) as Box<dyn AiServiceTrait>
    })
  }

  pub fn get_current_service(&self, logger: Logger) -> Option<Box<dyn AiServiceTrait>> {
    match self.selected_provider {
      AiProvider::GoogleGemini => self.get_google_gemini_service(logger),
      AiProvider::OpenAI => self.get_open_ai_service(logger),
      AiProvider::Anthropic => self.get_anthropic_service(logger),
      AiProvider::Grok => self.get_grok_service(logger),
      AiProvider::Deepseek => self.get_deepseek_service(logger),
      AiProvider::Qwen => self.get_qwen_service(logger),
      AiProvider::LmStudio => self.get_lm_studio_service(logger),
      AiProvider::Ollama => self.get_ollama_service(logger),
    }
  }
}

impl AiServiceFactory for AiConfig {
  fn create_service(&self, logger: Logger) -> Option<Box<dyn AiServiceTrait>> {
    self.get_current_service(logger)
  }
}
