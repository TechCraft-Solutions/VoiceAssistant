/* sys lib */
use serde::{Deserialize, Serialize};

/* models */
use crate::models::settings::SettingsModel;

/* services */
use crate::services::{
  google_gemini::GoogleGeminiService, lm_studio::LmStudioService, ollama::OllamaService,
};

/* traits */
use crate::traits::ai::{AiServiceFactory, AiServiceTrait};

#[derive(Debug, Serialize, Deserialize, Clone)]
#[allow(non_snake_case)]
pub struct GoogleGeminiConfig {
  pub apiKey: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[allow(non_snake_case)]
pub struct OpenAiConfig {
  pub apiKey: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[allow(non_snake_case)]
pub struct AnthropicConfig {
  pub apiKey: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[allow(non_snake_case)]
pub struct GrokConfig {
  pub apiKey: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[allow(non_snake_case)]
pub struct DeepseekConfig {
  pub apiKey: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[allow(non_snake_case)]
pub struct QwenConfig {
  pub apiKey: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[allow(non_snake_case)]
pub struct LmStudioConfig {
  pub address: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[allow(non_snake_case)]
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
#[allow(non_snake_case)]
pub struct AiConfig {
  pub selectedProvider: AiProvider,
  pub googleGeminiConfig: Option<GoogleGeminiConfig>,
  pub openAiConfig: Option<OpenAiConfig>,
  pub anthropicConfig: Option<AnthropicConfig>,
  pub grokConfig: Option<GrokConfig>,
  pub deepseekConfig: Option<DeepseekConfig>,
  pub qwenConfig: Option<QwenConfig>,
  pub lmStudioConfig: Option<LmStudioConfig>,
  pub ollamaConfig: Option<OllamaConfig>,
}

impl Default for AiConfig {
  fn default() -> Self {
    AiConfig {
      selectedProvider: AiProvider::GoogleGemini,
      googleGeminiConfig: Some(GoogleGeminiConfig {
        apiKey: String::new(),
      }),
      openAiConfig: Some(OpenAiConfig {
        apiKey: String::new(),
      }),
      anthropicConfig: Some(AnthropicConfig {
        apiKey: String::new(),
      }),
      grokConfig: Some(GrokConfig {
        apiKey: String::new(),
      }),
      deepseekConfig: Some(DeepseekConfig {
        apiKey: String::new(),
      }),
      qwenConfig: Some(QwenConfig {
        apiKey: String::new(),
      }),
      lmStudioConfig: Some(LmStudioConfig {
        address: "http://127.0.0.1:1234".to_string(),
      }),
      ollamaConfig: Some(OllamaConfig {
        address: "http://127.0.0.1:11434".to_string(),
        model: "llama3:8b".to_string(),
      }),
    }
  }
}

impl AiConfig {
  #[allow(non_snake_case)]
  pub fn setFromSettings(&mut self, settings: &SettingsModel) {
    let (
      selectedProvider,
      googleGeminiConfig,
      openAiConfig,
      anthropicConfig,
      grokConfig,
      deepseekConfig,
      qwenConfig,
      lmStudioConfig,
      ollamaConfig,
    ) = match settings.selectedAI.as_str() {
      "OpenAI GPT" => (
        AiProvider::OpenAI,
        self.googleGeminiConfig.clone(),
        if settings.openAiApiKey.is_empty() {
          None
        } else {
          Some(OpenAiConfig {
            apiKey: settings.openAiApiKey.clone(),
          })
        },
        self.anthropicConfig.clone(),
        self.grokConfig.clone(),
        self.deepseekConfig.clone(),
        self.qwenConfig.clone(),
        self.lmStudioConfig.clone(),
        self.ollamaConfig.clone(),
      ),
      "Google Gemini" => (
        AiProvider::GoogleGemini,
        if settings.googleGeminiApiKey.is_empty() {
          None
        } else {
          Some(GoogleGeminiConfig {
            apiKey: settings.googleGeminiApiKey.clone(),
          })
        },
        self.openAiConfig.clone(),
        self.anthropicConfig.clone(),
        self.grokConfig.clone(),
        self.deepseekConfig.clone(),
        self.qwenConfig.clone(),
        self.lmStudioConfig.clone(),
        self.ollamaConfig.clone(),
      ),
      "Anthropic Claude" => (
        AiProvider::Anthropic,
        self.googleGeminiConfig.clone(),
        self.openAiConfig.clone(),
        if settings.anthropicApiKey.is_empty() {
          None
        } else {
          Some(AnthropicConfig {
            apiKey: settings.anthropicApiKey.clone(),
          })
        },
        self.grokConfig.clone(),
        self.deepseekConfig.clone(),
        self.qwenConfig.clone(),
        self.lmStudioConfig.clone(),
        self.ollamaConfig.clone(),
      ),
      "Grok" => (
        AiProvider::Grok,
        self.googleGeminiConfig.clone(),
        self.openAiConfig.clone(),
        self.anthropicConfig.clone(),
        if settings.grokApiKey.is_empty() {
          None
        } else {
          Some(GrokConfig {
            apiKey: settings.grokApiKey.clone(),
          })
        },
        self.deepseekConfig.clone(),
        self.qwenConfig.clone(),
        self.lmStudioConfig.clone(),
        self.ollamaConfig.clone(),
      ),
      "Deepseek" => (
        AiProvider::Deepseek,
        self.googleGeminiConfig.clone(),
        self.openAiConfig.clone(),
        self.anthropicConfig.clone(),
        self.grokConfig.clone(),
        if settings.deepseekApiKey.is_empty() {
          None
        } else {
          Some(DeepseekConfig {
            apiKey: settings.deepseekApiKey.clone(),
          })
        },
        self.qwenConfig.clone(),
        self.lmStudioConfig.clone(),
        self.ollamaConfig.clone(),
      ),
      "Qwen" => (
        AiProvider::Qwen,
        self.googleGeminiConfig.clone(),
        self.openAiConfig.clone(),
        self.anthropicConfig.clone(),
        self.grokConfig.clone(),
        self.deepseekConfig.clone(),
        if settings.qwenApiKey.is_empty() {
          None
        } else {
          Some(QwenConfig {
            apiKey: settings.qwenApiKey.clone(),
          })
        },
        self.lmStudioConfig.clone(),
        self.ollamaConfig.clone(),
      ),
      "LM Studio" => (
        AiProvider::LmStudio,
        self.googleGeminiConfig.clone(),
        self.openAiConfig.clone(),
        self.anthropicConfig.clone(),
        self.grokConfig.clone(),
        self.deepseekConfig.clone(),
        self.qwenConfig.clone(),
        if settings.lmStudioAddress.is_empty() {
          None
        } else {
          Some(LmStudioConfig {
            address: settings.lmStudioAddress.clone(),
          })
        },
        self.ollamaConfig.clone(),
      ),
      "Ollama" => (
        AiProvider::Ollama,
        self.googleGeminiConfig.clone(),
        self.openAiConfig.clone(),
        self.anthropicConfig.clone(),
        self.grokConfig.clone(),
        self.deepseekConfig.clone(),
        self.qwenConfig.clone(),
        self.lmStudioConfig.clone(),
        if settings.ollamaAddress.is_empty() {
          None
        } else {
          Some(OllamaConfig {
            address: settings.ollamaAddress.clone(),
            model: settings.selectedOllamaModel.clone(),
          })
        },
      ),
      _ => (
        AiProvider::GoogleGemini,
        if settings.googleGeminiApiKey.is_empty() {
          None
        } else {
          Some(GoogleGeminiConfig {
            apiKey: settings.googleGeminiApiKey.clone(),
          })
        },
        self.openAiConfig.clone(),
        self.anthropicConfig.clone(),
        self.grokConfig.clone(),
        self.deepseekConfig.clone(),
        self.qwenConfig.clone(),
        self.lmStudioConfig.clone(),
        self.ollamaConfig.clone(),
      ),
    };

    self.selectedProvider = selectedProvider;
    self.googleGeminiConfig = googleGeminiConfig;
    self.openAiConfig = openAiConfig;
    self.anthropicConfig = anthropicConfig;
    self.grokConfig = grokConfig;
    self.deepseekConfig = deepseekConfig;
    self.qwenConfig = qwenConfig;
    self.lmStudioConfig = lmStudioConfig;
    self.ollamaConfig = ollamaConfig;
  }

  #[allow(non_snake_case)]
  pub fn getGoogleGeminiService(&self) -> Option<Box<dyn AiServiceTrait>> {
    self
      .googleGeminiConfig
      .as_ref()
      .map(|config| Box::new(GoogleGeminiService::new(config.clone())) as Box<dyn AiServiceTrait>)
  }

  #[allow(non_snake_case)]
  pub fn getOpenAiService(&self) -> Option<Box<dyn AiServiceTrait>> {
    // Placeholder - would need to implement OpenAI service
    None
  }

  #[allow(non_snake_case)]
  pub fn getAnthropicService(&self) -> Option<Box<dyn AiServiceTrait>> {
    // Placeholder - would need to implement Anthropic service
    None
  }

  #[allow(non_snake_case)]
  pub fn getGrokService(&self) -> Option<Box<dyn AiServiceTrait>> {
    // Placeholder - would need to implement Grok service
    None
  }

  #[allow(non_snake_case)]
  pub fn getDeepseekService(&self) -> Option<Box<dyn AiServiceTrait>> {
    // Placeholder - would need to implement Deepseek service
    None
  }

  #[allow(non_snake_case)]
  pub fn getQwenService(&self) -> Option<Box<dyn AiServiceTrait>> {
    // Placeholder - would need to implement Qwen service
    None
  }

  #[allow(non_snake_case)]
  pub fn getLmStudioService(&self) -> Option<Box<dyn AiServiceTrait>> {
    self
      .lmStudioConfig
      .as_ref()
      .map(|config| Box::new(LmStudioService::new(config.clone())) as Box<dyn AiServiceTrait>)
  }

  #[allow(non_snake_case)]
  pub fn getOllamaService(&self) -> Option<Box<dyn AiServiceTrait>> {
    self
      .ollamaConfig
      .as_ref()
      .map(|config| Box::new(OllamaService::new(config.clone())) as Box<dyn AiServiceTrait>)
  }

  #[allow(non_snake_case)]
  pub fn getCurrentService(&self) -> Option<Box<dyn AiServiceTrait>> {
    match self.selectedProvider {
      AiProvider::GoogleGemini => self.getGoogleGeminiService(),
      AiProvider::OpenAI => self.getOpenAiService(),
      AiProvider::Anthropic => self.getAnthropicService(),
      AiProvider::Grok => self.getGrokService(),
      AiProvider::Deepseek => self.getDeepseekService(),
      AiProvider::Qwen => self.getQwenService(),
      AiProvider::LmStudio => self.getLmStudioService(),
      AiProvider::Ollama => self.getOllamaService(),
    }
  }
}

impl AiServiceFactory for AiConfig {
  fn createService(&self) -> Option<Box<dyn AiServiceTrait>> {
    self.getCurrentService()
  }
}
