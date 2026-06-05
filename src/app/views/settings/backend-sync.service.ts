import { Response } from "@models/generated/response.model";
import { SettingsService } from "@services/settings.service";
import { ThemeService } from "@services/theme.service";
import { SettingsFormState, VoskModelStatus } from "./form-state";

export class BackendSyncService {
  constructor(
    private settingsService: SettingsService,
    private themeService: ThemeService
  ) {}

  async loadSettings(state: SettingsFormState): Promise<void> {
    const settings = await this.settingsService.loadSettings();
    console.log(
      "[BACKEND_SYNC] loadSettings from backend. debug_window_enabled=",
      settings.debug_window_enabled,
      "character_window_enabled=",
      settings.character_window_enabled
    );
    state.current_theme = settings.current_theme as "light" | "dark";
    state.selected_ai = settings.selected_ai;
    state.selected_vlm = settings.selected_vlm || state.available_vlms[0];
    state.selected_tts = settings.selected_tts;
    state.selected_stt = settings.selected_stt || state.available_stts[0];
    state.selected_voice_language = settings.selected_voice_language;
    state.open_ai_api_key = settings.open_ai_api_key;
    state.google_gemini_api_key = settings.google_gemini_api_key;
    state.anthropic_api_key = settings.anthropic_api_key;
    state.grok_api_key = settings.grok_api_key;
    state.deepseek_api_key = settings.deepseek_api_key;
    state.qwen_api_key = settings.qwen_api_key;
    state.lm_studio_address = settings.lm_studio_address;
    state.vlm_lm_studio_address = settings.vlm_lm_studio_address;
    state.ollama_address = settings.ollama_address;
    state.selected_ollama_model = settings.selected_ollama_model || "";
    state.local_tts_address = settings.local_tts_address;
    state.local_stt_models = settings.local_stt_models || [];
    state.wake_word = settings.wake_word;
    state.listening_timeout_seconds = settings.listening_timeout_seconds;
    state.listen_to_app_audio = settings.listen_to_app_audio;
    state.listening_mode =
      (settings.listening_mode as "microphone" | "microphone_apps" | "apps_only") || "microphone";
    state.character_window_enabled = settings.character_window_enabled;
    state.debug_window_enabled = settings.debug_window_enabled || false;
    state.tauri_stt_use_device = settings.tauri_stt_use_device || "";

    console.log(
      "[BACKEND_SYNC] loadSettings state updated. debug_window_enabled=",
      state.debug_window_enabled,
      "character_window_enabled=",
      state.character_window_enabled
    );
    this.themeService.initializeTheme(settings.current_theme as "light" | "dark");
  }

  updateIndices(state: SettingsFormState): void {
    state.selected_ai_index = state.available_ais.indexOf(state.selected_ai);
    if (state.selected_ai_index === -1) {
      state.selected_ai_index = 0;
      state.selected_ai = state.available_ais[0];
    }
    state.selected_vlm_index = state.available_vlms.indexOf(state.selected_vlm);
    if (state.selected_vlm_index === -1) {
      state.selected_vlm_index = 0;
      state.selected_vlm = state.available_vlms[0];
    }
    state.selected_tts_index = state.available_ttss.indexOf(state.selected_tts);
    if (state.selected_tts_index === -1) {
      state.selected_tts_index = 0;
      state.selected_tts = state.available_ttss[0];
    }
    state.selected_stt_index = state.available_stts.indexOf(state.selected_stt);
    if (state.selected_stt_index === -1) {
      state.selected_stt_index = 0;
      state.selected_stt = state.available_stts[0];
    }
  }

  async sendSettings(state: SettingsFormState): Promise<Response> {
    const settingsData = {
      current_theme: state.current_theme,
      selected_ai: state.selected_ai,
      selected_vlm: state.selected_vlm,
      selected_tts: state.selected_tts,
      selected_stt: state.selected_stt,
      selected_voice_language: state.selected_voice_language,
      open_ai_api_key: state.open_ai_api_key,
      google_gemini_api_key: state.google_gemini_api_key,
      anthropic_api_key: state.anthropic_api_key,
      grok_api_key: state.grok_api_key,
      deepseek_api_key: state.deepseek_api_key,
      qwen_api_key: state.qwen_api_key,
      lm_studio_address: state.lm_studio_address,
      vlm_lm_studio_address: state.vlm_lm_studio_address,
      ollama_address: state.ollama_address,
      selected_ollama_model: state.selected_ollama_model,
      local_tts_address: state.local_tts_address,
      local_stt_models: state.local_stt_models,
      local_stt_model_path: state.local_stt_model_path,
      wake_word: state.wake_word,
      listening_timeout_seconds: state.listening_timeout_seconds,
      listen_to_app_audio: state.listen_to_app_audio,
      listening_mode: state.listening_mode,
      app_audio_whitelist: [],
      character_window_enabled: state.character_window_enabled,
      debug_window_enabled: state.debug_window_enabled,
      tauri_stt_use_device: state.tauri_stt_use_device,
    };

    console.log(
      "[BACKEND_SYNC] sendSettings called. debug_window_enabled=",
      state.debug_window_enabled,
      "character_window_enabled=",
      state.character_window_enabled
    );

    await this.settingsService.saveSettings(settingsData as any);

    let settingsResponse: Response;
    console.log("[BACKEND_SYNC] window.__TAURI__ =", (window as any).__TAURI__);
    if ((window as any).__TAURI__) {
      const { invoke } = await import("@tauri-apps/api/core");
      try {
        console.log(
          "[BACKEND_SYNC] Invoking save_settings on backend with data:",
          JSON.stringify(settingsData, null, 2)
        );
        settingsResponse = await invoke("save_settings", { settings: settingsData });
        console.log(
          "[BACKEND_SYNC] save_settings returned:",
          JSON.stringify(settingsResponse, null, 2)
        );
      } catch (error) {
        console.error("Error saving settings to backend:", error);
        settingsResponse = { status: "error", message: String(error), data: undefined };
      }
    } else {
      console.log("[BACKEND_SYNC] Not running in Tauri, saving locally");
      settingsResponse = { status: "success", message: "Settings saved locally", data: undefined };
    }

    return settingsResponse;
  }

  async loadOllamaModels(state: SettingsFormState): Promise<void> {
    try {
      state.available_ollama_models = await this.settingsService.getOllamaAvailableModels();
    } catch (error) {
      console.error("Failed to load Ollama models:", error);
      state.available_ollama_models = [];
    }
  }

  async loadTauriSttInputDevices(state: SettingsFormState): Promise<void> {
    try {
      state.available_tauri_stt_input_devices =
        await this.settingsService.getTauriSttInputDevices();
    } catch (error) {
      console.error("Failed to load Tauri STT input devices:", error);
      state.available_tauri_stt_input_devices = [];
    }
  }

  getCurrentLocalModelPath(state: SettingsFormState): string | null {
    const model = state.local_stt_models.find((m) => m.language === state.selected_voice_language);
    return model ? model.path : null;
  }

  async loadVoskModelStatus(state: SettingsFormState): Promise<void> {
    try {
      const status = await this.settingsService.getVoskModelStatus();
      state.vosk_model_status = {
        english: status.english as VoskModelStatus,
        russian: status.russian as VoskModelStatus,
      };
    } catch (error) {
      console.error("Failed to load Vosk model status:", error);
      state.vosk_model_status = { english: "not_found", russian: "not_found" };
    }
  }

  async downloadVoskModel(
    state: SettingsFormState,
    language: string,
    targetPath: string
  ): Promise<void> {
    state.vosk_model_download_progress = 0;
    const langKey = language.toLowerCase() as "english" | "russian";
    state.vosk_model_status[langKey] = "downloading";

    try {
      await this.settingsService.downloadVoskModel(language, targetPath, (progress) => {
        state.vosk_model_download_progress = progress;
      });
      state.vosk_model_status[langKey] = "ready";
      state.vosk_model_download_progress = 0;
    } catch (error) {
      console.error("Failed to download Vosk model:", error);
      state.vosk_model_status[langKey] = "error";
    }
  }

  async validateModelPath(language: string, path: string): Promise<boolean> {
    try {
      return await this.settingsService.validateModelPath(language, path);
    } catch (error) {
      console.error("Failed to validate model path:", error);
      return false;
    }
  }

  async loadDefaultSttModelPath(state: SettingsFormState): Promise<void> {
    try {
      state.default_stt_path = await this.settingsService.getDefaultSttModelPath();
    } catch (error) {
      console.error("Failed to load default STT model path:", error);
      state.default_stt_path = "";
    }
  }

  async loadDefaultTtsModelPath(state: SettingsFormState): Promise<void> {
    try {
      state.default_tts_path = await this.settingsService.getDefaultTtsModelPath();
    } catch (error) {
      console.error("Failed to load default TTS model path:", error);
      state.default_tts_path = "";
    }
  }

  async loadAvailableSttModels(state: SettingsFormState): Promise<void> {
    if (!state.default_stt_path) {
      await this.loadDefaultSttModelPath(state);
    }
    try {
      const models = await this.settingsService.listDirectory(state.default_stt_path, "");
      state.available_stt_models = models;
    } catch (error) {
      console.error("Failed to load available STT models:", error);
      state.available_stt_models = [];
    }
  }

  async loadAvailableTtsModels(state: SettingsFormState): Promise<void> {
    if (!state.default_tts_path) {
      await this.loadDefaultTtsModelPath(state);
    }
    try {
      const models = await this.settingsService.listDirectory(state.default_tts_path, ".onnx");
      state.available_tts_models = models;
    } catch (error) {
      console.error("Failed to load available TTS models:", error);
      state.available_tts_models = [];
    }
  }
}
