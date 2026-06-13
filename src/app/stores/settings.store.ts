import { Injectable, signal, computed, inject } from "@angular/core";
import { SettingsModel } from "@models/generated/settings.model";
import { LoggingService } from "@services/logging.service";

export interface SettingsState extends SettingsModel {}

const initialSettingsState: SettingsState = {
  current_theme: "dark",
  selected_ai: "",
  selected_vlm: "",
  selected_tts: "",
  selected_stt: "",
  selected_voice_language: "en",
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
  wake_word: "",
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
  private logger = inject(LoggingService);

  private readonly _state = signal<SettingsState>(initialSettingsState);
  private readonly _loading = signal(false);
  private readonly _loaded = signal(false);

  readonly state = this._state.asReadonly();
  readonly loading = this._loading.asReadonly();
  readonly loaded = this._loaded.asReadonly();

  readonly currentTheme = computed(() => this._state().current_theme);
  readonly selectedAi = computed(() => this._state().selected_ai);
  readonly selectedVlm = computed(() => this._state().selected_vlm);
  readonly debugWindowEnabled = computed(() => this._state().debug_window_enabled);
  readonly characterWindowEnabled = computed(() => this._state().character_window_enabled);
  readonly wakeWord = computed(() => this._state().wake_word);
  readonly listeningTimeout = computed(() => this._state().listening_timeout_seconds);
  readonly listenToAppAudio = computed(() => this._state().listen_to_app_audio);
  readonly listeningMode = computed(() => this._state().listening_mode);

  updateSettings(partial: Partial<SettingsState>): void {
    this._state.update((current) => ({ ...current, ...partial }));
  }

  setSettings(settings: SettingsState): void {
    this._state.set(settings);
    this._loaded.set(true);
  }

  reset(): void {
    this._state.set(initialSettingsState);
    this._loaded.set(false);
  }

  setLoading(loading: boolean): void {
    this._loading.set(loading);
  }
}
