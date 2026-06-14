import { Injectable, inject } from "@angular/core";
import { invoke } from "@tauri-apps/api/core";
import { appDataDir, join } from "@tauri-apps/api/path";
import { exists, mkdir, readTextFile, writeTextFile } from "@tauri-apps/plugin-fs";
import { LoggingService } from "@services/logging.service";
import { getLoggingService } from "@tauri-apps/logger";
import { DEFAULT_API_PORT, OLLAMA_API_PORT } from "../../shared/utils/constants";

export interface ConfigFiles {
  settings: string;
  commands: string;
  aiProviders: string;
  vlmProviders: string;
  ttsProviders: string;
  sttProviders: string;
  ui: string;
}

const DEFAULT_FILES: ConfigFiles = {
  settings: "settings.json",
  commands: "commands.json",
  aiProviders: "providers/ai.json",
  vlmProviders: "providers/vlm.json",
  ttsProviders: "providers/tts.json",
  sttProviders: "providers/stt.json",
  ui: "ui.json",
};

const DEFAULT_CONFIGS = {
  settings: {
    current_theme: "light",
    selected_ai: "ollama",
    selected_vlm: "ollama",
    selected_tts: "google_tts",
    selected_stt: "local_stt",
    selected_voice_language: "English",
    open_ai_api_key: "",
    google_gemini_api_key: "",
    anthropic_api_key: "",
    grok_api_key: "",
    deepseek_api_key: "",
    qwen_api_key: "",
    lm_studio_address: `http://127.0.0.1:${DEFAULT_API_PORT}`,
    vlm_lm_studio_address: `http://127.0.0.1:${DEFAULT_API_PORT}`,
    ollama_address: `http://127.0.0.1:${OLLAMA_API_PORT}`,
    selected_ollama_model: "llama2",
    local_tts_address: "",
    local_stt_models: [],
    wake_word: "ella",
    listening_timeout_seconds: 30,
    listen_to_app_audio: false,
    listening_mode: "microphone",
    app_audio_whitelist: [],
    character_window_enabled: false,
    debug_window_enabled: false,
    tauri_stt_use_device: "",
  },
  commands: {
    version: "1.0",
    lastUpdated: new Date().toISOString(),
    commands: [],
  },
  providers: {
    openai: {
      id: "openai",
      name: "OpenAI",
      apiKey: "",
      endpoint: "",
      models: ["gpt-4", "gpt-3.5-turbo"],
      enabled: false,
    },
    gemini: {
      id: "gemini",
      name: "Google Gemini",
      apiKey: "",
      endpoint: "",
      models: ["gemini-pro", "gemini-pro-vision"],
      enabled: false,
    },
    anthropic: {
      id: "anthropic",
      name: "Anthropic",
      apiKey: "",
      endpoint: "",
      models: ["claude-3-opus", "claude-3-sonnet"],
      enabled: false,
    },
    grok: {
      id: "grok",
      name: "Grok",
      apiKey: "",
      endpoint: "",
      models: ["grok-2", "grok-1"],
      enabled: false,
    },
    deepseek: {
      id: "deepseek",
      name: "DeepSeek",
      apiKey: "",
      endpoint: "",
      models: ["deepseek-chat", "deepseek-coder"],
      enabled: false,
    },
    qwen: {
      id: "qwen",
      name: "Qwen",
      apiKey: "",
      endpoint: "",
      models: ["qwen-turbo", "qwen-max"],
      enabled: false,
    },
    ollama: {
      id: "ollama",
      name: "Ollama",
      apiKey: "",
      endpoint: `http://127.0.0.1:${OLLAMA_API_PORT}`,
      models: ["llama2", "mistral", "codellama"],
      enabled: true,
    },
    lmstudio: {
      id: "lmstudio",
      name: "LM Studio",
      apiKey: "",
      endpoint: `http://127.0.0.1:${DEFAULT_API_PORT}`,
      models: [],
      enabled: false,
    },
  },
  ui: {
    theme: "light",
    notifications: { enabled: true, duration: 3000 },
    shortcuts: { pushToTalk: "Ctrl+Shift+V" },
  },
};

@Injectable({ providedIn: "root" })
export class JsonDbService {
  private logger = getLoggingService();
  private configDir = "";
  private initialized = false;

  constructor() {
    this.logger.debug("JsonDbService: Initialized", { context: "JsonDbService" });
  }

  async initialize(): Promise<void> {
    if (this.initialized) return;

    this.logger.debug("Initializing JSON DB", { context: "JsonDbService" });

    const appData = await appDataDir();
    this.configDir = await join(appData, "config");

    const dirExists = await exists(this.configDir);
    if (!dirExists) {
      await mkdir(this.configDir, { recursive: true });

      const providersDir = await join(this.configDir, "providers");
      await mkdir(providersDir, { recursive: true });
    }

    await this.initializeDefaults();

    this.initialized = true;
    this.logger.info("JSON DB initialized", { context: "JsonDbService", configDir: this.configDir });
  }

  private async initializeDefaults(): Promise<void> {
    await this.ensureConfig("settings", DEFAULT_CONFIGS.settings);
    await this.ensureConfig("ui", DEFAULT_CONFIGS.ui);
    await this.ensureConfig("aiProviders", DEFAULT_CONFIGS.providers);
    await this.ensureConfig("commands", DEFAULT_CONFIGS.commands);
  }

  private async ensureConfig(key: keyof ConfigFiles, defaultData: object): Promise<void> {
    const filePath = await this.getFilePath(key);
    const fileExists = await exists(filePath);

    if (!fileExists) {
      await writeTextFile(filePath, JSON.stringify(defaultData, null, 2));
      this.logger.debug("Created default config", { context: "JsonDbService", key });
    }
  }

  private async getFilePath(key: keyof ConfigFiles): Promise<string> {
    const fileName = DEFAULT_FILES[key];

    if (fileName.startsWith("providers/")) {
      return await join(this.configDir, fileName);
    }

    return await join(this.configDir, fileName);
  }

  async read<T>(key: keyof ConfigFiles): Promise<T> {
    await this.initialize();

    const filePath = await this.getFilePath(key);
    const content = await readTextFile(filePath);
    return JSON.parse(content) as T;
  }

  async write<T>(key: keyof ConfigFiles, data: T): Promise<void> {
    await this.initialize();

    const filePath = await this.getFilePath(key);
    await writeTextFile(filePath, JSON.stringify(data, null, 2));
  }

  async update<T>(key: keyof ConfigFiles, partial: Partial<T>): Promise<void> {
    const current = await this.read<T>(key);
    const updated = { ...current, ...partial };
    await this.write(key, updated);
  }

  async exists(key: keyof ConfigFiles): Promise<boolean> {
    await this.initialize();
    const filePath = await this.getFilePath(key);
    return await exists(filePath);
  }

  getConfigDir(): string {
    return this.configDir;
  }
}
