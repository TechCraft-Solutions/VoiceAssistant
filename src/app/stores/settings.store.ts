import { Injectable, signal, computed, inject } from "@angular/core";
import { SettingsModel, SettingsLocalModel } from "@models/generated/settings.model";
import { LoggingService } from "@services/logging.service";
import { getLoggingService } from "@tauri-apps/logger";
import { SettingsService } from "@services/settings.service";
import { ThemeService } from "@services/theme.service";

export interface SettingsState extends SettingsModel {}

const DEFAULT_SETTINGS: SettingsState = {
  current_theme: "dark",
  selected_ai: "OpenAI GPT",
  selected_vlm: "Google Gemini",
  selected_tts: "Google TTS",
  selected_stt: "Google STT",
  selected_voice_language: "English",
  open_ai_api_key: "",
  google_gemini_api_key: "",
  anthropic_api_key: "",
  grok_api_key: "",
  deepseek_api_key: "",
  qwen_api_key: "",
  lm_studio_address: "",
  vlm_lm_studio_address: "",
  ollama_address: "",
  selected_ollama_model: "",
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
};

@Injectable({ providedIn: "root" })
export class SettingsStore {
  private logger = getLoggingService();
  private settingsService = inject(SettingsService);
  private themeService = inject(ThemeService);

  private readonly _state = signal<SettingsState>(DEFAULT_SETTINGS);
  private readonly _loading = signal(false);
  private readonly _loaded = signal(false);

  readonly state = this._state.asReadonly();
  readonly loading = this._loading.asReadonly();
  readonly loaded = this._loaded.asReadonly();

  readonly currentTheme = computed(() => this._state().current_theme);
  readonly selectedAi = computed(() => this._state().selected_ai);
  readonly selectedVlm = computed(() => this._state().selected_vlm);
  readonly selectedTts = computed(() => this._state().selected_tts);
  readonly selectedStt = computed(() => this._state().selected_stt);
  readonly debugWindowEnabled = computed(() => this._state().debug_window_enabled);
  readonly characterWindowEnabled = computed(() => this._state().character_window_enabled);
  readonly wakeWord = computed(() => this._state().wake_word);
  readonly listeningTimeout = computed(() => this._state().listening_timeout_seconds);
  readonly listenToAppAudio = computed(() => this._state().listen_to_app_audio);
  readonly listeningMode = computed(() => this._state().listening_mode);
  readonly localSttModels = computed(() => this._state().local_stt_models);
  readonly localTtsAddress = computed(() => this._state().local_tts_address);
  readonly tauriSttUseDevice = computed(() => this._state().tauri_stt_use_device);

  readonly availableAis = signal([
    "OpenAI GPT",
    "Google Gemini",
    "Anthropic Claude",
    "Grok",
    "Deepseek",
    "Qwen",
    "LM Studio",
    "Ollama",
  ]);

  readonly availableVlms = signal(["Google Gemini", "LM Studio"]);
  readonly availableTtss = signal(["Google TTS", "Local TTS"]);
  readonly availableStts = signal(["Google STT", "Local STT", "Tauri STT"]);

  readonly selectedAiIndex = computed(() => this.availableAis().indexOf(this._state().selected_ai));
  readonly selectedVlmIndex = computed(() =>
    this.availableVlms().indexOf(this._state().selected_vlm)
  );
  readonly selectedTtsIndex = computed(() =>
    this.availableTtss().indexOf(this._state().selected_tts)
  );
  readonly selectedSttIndex = computed(() =>
    this.availableStts().indexOf(this._state().selected_stt)
  );

  async loadSettings(): Promise<void> {
    this._loading.set(true);
    try {
      const settings = await this.settingsService.loadSettings();
      this._state.set(settings as SettingsState);
      this.themeService.initializeTheme(settings.current_theme as "light" | "dark");
      this._loaded.set(true);
    } catch (error) {
      this.logger.error("Failed to load settings:", error, { context: "SettingsStore" });
    } finally {
      this._loading.set(false);
    }
  }

  async saveSettings(): Promise<void> {
    try {
      await this.settingsService.saveSettings(this._state() as SettingsModel);
    } catch (error) {
      this.logger.error("Failed to save settings:", error, { context: "SettingsStore" });
    }
  }

  updateSettings(partial: Partial<SettingsState>): void {
    this._state.update((current) => ({ ...current, ...partial }));
  }

  setSettings(settings: SettingsState): void {
    this._state.set(settings);
    this._loaded.set(true);
  }

  updateAiSelection(index: number): void {
    const ai = this.availableAis()[index];
    if (ai) {
      this.updateSettings({ selected_ai: ai });
    }
  }

  updateVlmSelection(index: number): void {
    const vlm = this.availableVlms()[index];
    if (vlm) {
      this.updateSettings({ selected_vlm: vlm });
    }
  }

  updateTtsSelection(index: number): void {
    const tts = this.availableTtss()[index];
    if (tts) {
      this.updateSettings({ selected_tts: tts });
    }
  }

  updateSttSelection(index: number): void {
    const stt = this.availableStts()[index];
    if (stt) {
      this.updateSettings({ selected_stt: stt });
    }
  }

  updateTheme(theme: "light" | "dark"): void {
    this.updateSettings({ current_theme: theme });
    this.themeService.setTheme(theme);
  }

  updateVoiceLanguage(language: string): void {
    this.updateSettings({ selected_voice_language: language });
  }

  updateWakeWord(wakeWord: string): void {
    this.updateSettings({ wake_word: wakeWord });
  }

  updateListeningTimeout(seconds: number): void {
    this.updateSettings({ listening_timeout_seconds: seconds });
  }

  updateListenToAppAudio(enabled: boolean): void {
    this.updateSettings({ listen_to_app_audio: enabled });
  }

  updateListeningMode(mode: "microphone" | "microphone_apps" | "apps_only"): void {
    this.updateSettings({ listening_mode: mode });
  }

  updateDebugWindowEnabled(enabled: boolean): void {
    this.updateSettings({ debug_window_enabled: enabled });
  }

  updateCharacterWindowEnabled(enabled: boolean): void {
    this.updateSettings({ character_window_enabled: enabled });
  }

  updateLocalSttModelPath(language: string, path: string): void {
    const models = [...this._state().local_stt_models];
    const existingIndex = models.findIndex((m) => m.language === language);
    if (existingIndex >= 0) {
      models[existingIndex] = { language, path };
    } else {
      models.push({ language, path });
    }
    this.updateSettings({ local_stt_models: models });
  }

  updateApiKey(provider: string, key: string): void {
    switch (provider) {
      case "openai":
        this.updateSettings({ open_ai_api_key: key });
        break;
      case "gemini":
        this.updateSettings({ google_gemini_api_key: key });
        break;
      case "anthropic":
        this.updateSettings({ anthropic_api_key: key });
        break;
      case "grok":
        this.updateSettings({ grok_api_key: key });
        break;
      case "deepseek":
        this.updateSettings({ deepseek_api_key: key });
        break;
      case "qwen":
        this.updateSettings({ qwen_api_key: key });
        break;
    }
  }

  updateAiAddress(provider: string, address: string): void {
    switch (provider) {
      case "lmstudio":
        this.updateSettings({ lm_studio_address: address });
        break;
      case "ollama":
        this.updateSettings({ ollama_address: address });
        break;
      case "vlm_lmstudio":
        this.updateSettings({ vlm_lm_studio_address: address });
        break;
    }
  }

  updateOllamaModel(model: string): void {
    this.updateSettings({ selected_ollama_model: model });
  }

  updateLocalTtsAddress(address: string): void {
    this.updateSettings({ local_tts_address: address });
  }

  updateTauriSttDevice(device: string): void {
    this.updateSettings({ tauri_stt_use_device: device });
  }

  reset(): void {
    this._state.set(DEFAULT_SETTINGS);
    this._loaded.set(false);
  }

  setLoading(loading: boolean): void {
    this._loading.set(loading);
  }
}
