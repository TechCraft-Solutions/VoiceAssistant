import {
  Component,
  OnInit,
  ChangeDetectorRef,
  ChangeDetectionStrategy,
  inject,
} from "@angular/core";
import { CommonModule } from "@angular/common";
import { FormsModule } from "@angular/forms";

import { MatIconModule } from "@angular/material/icon";

import { SettingsChangedPayload } from "@models/api.models";
import { Response } from "@models/generated/response.model";
import { SettingsModel } from "@models/generated/settings.model";
import { VoskModelInfo, VoskModelStatus } from "./form-state";

import { ThemeService } from "@services/theme.service";
import { SettingsService } from "@services/settings.service";
import { BackendSyncService } from "./backend-sync.service";
import { LoggingService } from "@services/logging.service";
import { getLoggingService } from "@tauri-apps/logger";
import { SettingsStore, SettingsState } from "@stores/settings.store";

import { SettingsFormState, createInitialFormState } from "./form-state";
import { ToggleComponent } from "@components/ui/toggle/toggle.component";
import { InputComponent } from "@components/ui/input/input.component";
import { SelectComponent, SelectOption } from "@components/ui/select/select.component";
import { TabsComponent, Tab } from "@components/ui/tabs/tabs.component";
import { AccordionComponent } from "@components/ui/accordion/accordion.component";
import { BadgeComponent } from "@components/ui/badge/badge.component";
import { ButtonComponent } from "@components/ui/button/button.component";

@Component({
  selector: "app-settings",
  standalone: true,
  imports: [
    CommonModule,
    FormsModule,
    MatIconModule,
    ToggleComponent,
    InputComponent,
    SelectComponent,
    TabsComponent,
    AccordionComponent,
    BadgeComponent,
    ButtonComponent,
  ],
  templateUrl: "./settings.view.html",
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SettingsView implements OnInit {
  store = inject(SettingsStore);
  private themeService = inject(ThemeService);
  private settingsService = inject(SettingsService);
  private cdr = inject(ChangeDetectorRef);
  private logger = getLoggingService();
  private backendSync = inject(BackendSyncService);

  currentTheme: "light" | "dark" = "light";
  formState: SettingsFormState = createInitialFormState();

  get character_window_enabled() {
    return this.formState.character_window_enabled;
  }
  set character_window_enabled(v: boolean) {
    this.formState.character_window_enabled = v;
  }
  get debug_window_enabled() {
    return this.formState.debug_window_enabled;
  }
  set debug_window_enabled(v: boolean) {
    this.formState.debug_window_enabled = v;
  }
  get open_ai_api_key() {
    return this.formState.open_ai_api_key;
  }
  set open_ai_api_key(v: string) {
    this.formState.open_ai_api_key = v;
  }
  get google_gemini_api_key() {
    return this.formState.google_gemini_api_key;
  }
  set google_gemini_api_key(v: string) {
    this.formState.google_gemini_api_key = v;
  }
  get anthropic_api_key() {
    return this.formState.anthropic_api_key;
  }
  set anthropic_api_key(v: string) {
    this.formState.anthropic_api_key = v;
  }
  get grok_api_key() {
    return this.formState.grok_api_key;
  }
  set grok_api_key(v: string) {
    this.formState.grok_api_key = v;
  }
  get deepseek_api_key() {
    return this.formState.deepseek_api_key;
  }
  set deepseek_api_key(v: string) {
    this.formState.deepseek_api_key = v;
  }
  get qwen_api_key() {
    return this.formState.qwen_api_key;
  }
  set qwen_api_key(v: string) {
    this.formState.qwen_api_key = v;
  }
  get lm_studio_address() {
    return this.formState.lm_studio_address;
  }
  set lm_studio_address(v: string) {
    this.formState.lm_studio_address = v;
  }
  get vlm_lm_studio_address() {
    return this.formState.vlm_lm_studio_address;
  }
  set vlm_lm_studio_address(v: string) {
    this.formState.vlm_lm_studio_address = v;
  }
  get ollama_address() {
    return this.formState.ollama_address;
  }
  set ollama_address(v: string) {
    this.formState.ollama_address = v;
  }
  get selected_ollama_model() {
    return this.formState.selected_ollama_model;
  }
  set selected_ollama_model(v: string) {
    this.formState.selected_ollama_model = v;
  }
  get selected_voice_language() {
    return this.formState.selected_voice_language;
  }
  set selected_voice_language(v: string) {
    this.formState.selected_voice_language = v;
  }
  get current_model_path() {
    return this.formState.current_model_path;
  }
  set current_model_path(v: string) {
    this.formState.current_model_path = v;
  }
  get vosk_model_status() {
    return this.formState.vosk_model_status;
  }
  get vosk_model_download_progress() {
    return this.formState.vosk_model_download_progress;
  }
  set vosk_model_download_progress(v: number) {
    this.formState.vosk_model_download_progress = v;
  }
  get tauri_stt_use_device() {
    return this.formState.tauri_stt_use_device;
  }
  set tauri_stt_use_device(v: string) {
    this.formState.tauri_stt_use_device = v;
  }
  get wake_word() {
    return this.formState.wake_word;
  }
  set wake_word(v: string) {
    this.formState.wake_word = v;
  }
  get listening_timeout_seconds() {
    return this.formState.listening_timeout_seconds;
  }
  set listening_timeout_seconds(v: number) {
    this.formState.listening_timeout_seconds = v;
  }
  get local_tts_address() {
    return this.formState.local_tts_address;
  }
  set local_tts_address(v: string) {
    this.formState.local_tts_address = v;
  }

  apiKeysAccordionItems = [
    {
      id: "apikeys",
      title: "API Keys",
      description: "Manage your API keys for AI services",
      icon: "key",
    },
  ];

  aiAccordionItems = [
    {
      id: "aitext",
      title: "AI Text Generation",
      description: "Configure AI text generation services",
      icon: "smart_toy",
    },
  ];

  vlmAccordionItems = [
    {
      id: "vlm",
      title: "Vision Language Model",
      description: "Configure image-based AI processing",
      icon: "image_search",
    },
  ];

  voiceAccordionItems = [
    {
      id: "voice",
      title: "Voice Recognition",
      description: "Configure voice recognition settings",
      icon: "mic",
    },
  ];

  ttsAccordionItems = [
    {
      id: "tts",
      title: "Text-to-Speech",
      description: "Configure TTS providers",
      icon: "volume_up",
    },
  ];

  aiTabs: Tab[] = [
    { id: "openai", label: "OpenAI GPT" },
    { id: "gemini", label: "Google Gemini" },
    { id: "anthropic", label: "Anthropic Claude" },
    { id: "grok", label: "Grok" },
    { id: "deepseek", label: "Deepseek" },
    { id: "qwen", label: "Qwen" },
    { id: "lmstudio", label: "LM Studio" },
    { id: "ollama", label: "Ollama" },
  ];

  vlmTabs: Tab[] = [
    { id: "gemini", label: "Google Gemini" },
    { id: "lmstudio", label: "LM Studio" },
  ];

  sttTabs: Tab[] = [
    { id: "google", label: "Google STT" },
    { id: "local", label: "Local STT" },
    { id: "tauri", label: "Tauri STT" },
  ];

  ttsTabs: Tab[] = [
    { id: "google", label: "Google TTS" },
    { id: "local", label: "Local TTS" },
  ];

  selectedAiTab = "openai";
  selectedVlmTab = "gemini";
  selectedSttTab = "google";
  selectedTtsTab = "google";

  languageOptions: SelectOption[] = [
    { value: "English", label: "English" },
    { value: "Russian", label: "Russian" },
  ];

  get ollamaModelOptions(): SelectOption[] {
    return this.formState.available_ollama_models.map((m) => ({ value: m, label: m }));
  }

  get sttModelOptions(): SelectOption[] {
    return this.formState.available_stt_models.map((m) => ({ value: m, label: m }));
  }

  get ttsModelOptions(): SelectOption[] {
    return this.formState.available_tts_models.map((m) => ({ value: m, label: m }));
  }

  get microphoneOptions(): SelectOption[] {
    return [
      { value: "", label: "Default" },
      ...this.formState.available_tauri_stt_input_devices.map((d) => ({ value: d, label: d })),
    ];
  }

  get currentSttModel(): string {
    if (this.formState.available_stt_models.length > 0 && this.formState.current_model_path) {
      return this.formState.current_model_path.split("/").pop() || "";
    }
    return "";
  }

  set currentSttModel(v: string) {
    if (this.formState.default_stt_path && v) {
      this.formState.current_model_path = `${this.formState.default_stt_path}/${v}`;
    }
  }

  get currentTtsModel(): string {
    if (this.formState.available_tts_models.length > 0 && this.formState.local_tts_address) {
      return this.formState.local_tts_address.split("/").pop() || "";
    }
    return "";
  }

  set currentTtsModel(v: string) {
    if (this.formState.default_tts_path && v) {
      this.formState.local_tts_address = `${this.formState.default_tts_path}/${v}`;
    }
  }

  private settingsChangeListener: ((settings: Partial<SettingsModel>) => void) | null = null;

  getVoskStatusVariant(status: VoskModelStatus): "success" | "warning" | "error" | "secondary" {
    switch (status) {
      case "ready":
        return "success";
      case "downloading":
        return "warning";
      case "error":
        return "error";
      default:
        return "secondary";
    }
  }

  getVoskStatusText(status: VoskModelStatus): string {
    switch (status) {
      case "ready":
        return "Ready";
      case "downloading":
        return "Downloading...";
      case "error":
        return "Error";
      case "not_found":
        return "Not Found";
    }
  }

  onAccordionToggle(_itemId: string): void {}

  onAiTabChange(tabId: string): void {
    this.selectedAiTab = tabId;
  }

  onVlmTabChange(tabId: string): void {
    this.selectedVlmTab = tabId;
  }

  onSttTabChange(tabId: string): void {
    this.selectedSttTab = tabId;
  }

  onTtsTabChange(tabId: string): void {
    this.selectedTtsTab = tabId;
  }

  async loadVoskModelStatus(): Promise<void> {
    try {
      const status = await this.settingsService.getVoskModelStatus();
      this.formState.vosk_model_status = {
        english: status.english as VoskModelStatus,
        russian: status.russian as VoskModelStatus,
      };
    } catch (error) {
      this.logger.error("Failed to load Vosk model status:", error, { context: "Settings" });
      this.formState.vosk_model_status = { english: "not_found", russian: "not_found" };
    }
  }

  async downloadVoskModel(language: string, targetPath: string): Promise<void> {
    this.formState.vosk_model_download_progress = 0;
    const langKey = language.toLowerCase() as "english" | "russian";
    this.formState.vosk_model_status[langKey] = "downloading";

    try {
      await this.settingsService.downloadVoskModel(language, targetPath, (progress) => {
        this.formState.vosk_model_download_progress = progress;
      });
      this.formState.vosk_model_status[langKey] = "ready";
      this.formState.vosk_model_download_progress = 0;
    } catch (error) {
      this.logger.error("Failed to download Vosk model:", error, { context: "Settings" });
      this.formState.vosk_model_status[langKey] = "error";
    }
  }

  async validateModelPath(language: string, path: string): Promise<boolean> {
    return this.settingsService.validateModelPath(language, path);
  }

  async ngOnInit(): Promise<void> {
    this.currentTheme = this.themeService.getCurrentTheme();
    await this.loadSettingsFromBackend();
    await this.startSettingsSubscription();
    await Promise.all([
      this.loadTauriSttInputDevices(),
      this.loadVoskModelStatus(),
      this.loadAvailableSttModels(),
      this.loadAvailableTtsModels(),
    ]);
  }

  async startSettingsSubscription(): Promise<void> {
    this.settingsChangeListener = (settings: Partial<SettingsModel>) => {
      if (settings && settings["current_theme"]) {
        this.themeService.setTheme(settings["current_theme"] as "light" | "dark");
      }
      if (settings && typeof settings === "object") {
        this.formState.debug_window_enabled = settings.debug_window_enabled ?? false;
        this.formState.character_window_enabled = settings.character_window_enabled ?? false;
        this.cdr.detectChanges();
      }
    };
    if (this.settingsChangeListener) {
      this.settingsService.addSettingsChangeListener(this.settingsChangeListener);
    }
    await this.settingsService.listenersWindows();
  }

  ngOnDestroy(): void {
    if (this.settingsChangeListener) {
      this.settingsService.removeSettingsChangeListener(this.settingsChangeListener);
    }
  }

  async loadSettingsFromBackend(): Promise<void> {
    const settings = await this.settingsService.loadSettings();
    this.backendSync.mapSettingsToFormState(settings, this.formState);
    this.currentTheme = this.formState.current_theme;
    this.backendSync.updateIndices(this.formState);
    this.store.setSettings(this.formState as unknown as SettingsState);
    await this.loadOllamaModels();
  }

  updateIndices(): void {
    this.backendSync.updateIndices(this.formState);
  }

  async loadTauriSttInputDevices(): Promise<void> {
    try {
      this.formState.available_tauri_stt_input_devices =
        await this.settingsService.getTauriSttInputDevices();
    } catch (error) {
      this.logger.error("Failed to load Tauri STT input devices:", error, { context: "Settings" });
      this.formState.available_tauri_stt_input_devices = [];
    }
  }

  async toggleTheme(): Promise<void> {
    this.themeService.toggleTheme();
    this.currentTheme = this.themeService.getCurrentTheme();
    this.formState.current_theme = this.currentTheme;
    this.store.updateTheme(this.currentTheme);
    await this.sendSettingsToBackend();
  }

  async onAIChange(): Promise<void> {
    this.formState.selected_ai = this.formState.available_ais[this.formState.selected_ai_index];
    this.store.updateAiSelection(this.formState.selected_ai_index);
    await this.sendSettingsToBackend();
  }

  async onVlmChange(): Promise<void> {
    this.formState.selected_vlm = this.formState.available_vlms[this.formState.selected_vlm_index];
    this.store.updateVlmSelection(this.formState.selected_vlm_index);
    await this.sendSettingsToBackend();
  }

  async onTTSChange(): Promise<void> {
    this.formState.selected_tts = this.formState.available_ttss[this.formState.selected_tts_index];
    this.store.updateTtsSelection(this.formState.selected_tts_index);
    await this.sendSettingsToBackend();
  }

  async onSTTChange(): Promise<void> {
    this.formState.selected_stt = this.formState.available_stts[this.formState.selected_stt_index];
    this.store.updateSttSelection(this.formState.selected_stt_index);
    await this.sendSettingsToBackend();
  }

  async onVoiceLanguageChange(): Promise<void> {
    this.formState.current_model_path =
      this.backendSync.getCurrentLocalModelPath(this.formState) || "";
    this.store.updateVoiceLanguage(this.formState.selected_voice_language);
    await this.sendSettingsToBackend();
  }

  async onSettingChange(): Promise<void> {
    await this.sendSettingsToBackend();
  }

  async loadOllamaModels(): Promise<void> {
    try {
      this.formState.available_ollama_models =
        await this.settingsService.getOllamaAvailableModels();
    } catch (error) {
      this.logger.error("Failed to load Ollama models:", error, { context: "Settings" });
      this.formState.available_ollama_models = [];
    }
  }

  getCurrentLocalModelPath(): string | null {
    return this.backendSync.getCurrentLocalModelPath(this.formState);
  }

  async onModelPathChange(): Promise<void> {
    if (this.formState.selected_voice_language && this.formState.current_model_path) {
      const existingIndex = this.formState.local_stt_models.findIndex(
        (m) => m.language === this.formState.selected_voice_language
      );
      if (existingIndex >= 0) {
        this.formState.local_stt_models[existingIndex].path = this.formState.current_model_path;
      } else {
        this.formState.local_stt_models.push({
          language: this.formState.selected_voice_language,
          path: this.formState.current_model_path,
        });
      }
      this.store.updateLocalSttModelPath(
        this.formState.selected_voice_language,
        this.formState.current_model_path
      );
      await this.onSettingChange();
    }
  }

  async sendSettingsToBackend(): Promise<Response> {
    const settingsData = this.backendSync.mapFormStateToSettings(this.formState);
    await this.settingsService.saveSettings(settingsData);
    return { status: "success", message: "Settings saved", data: undefined };
  }

  async openFolderDialog(): Promise<void> {
    try {
      const selected = await this.settingsService.openFolderDialog(
        this.formState.current_model_path || undefined
      );
      if (selected) {
        this.formState.current_model_path = selected;
        this.onModelPathChange();
      }
    } catch (error) {
      this.logger.error("Error opening folder dialog:", error, { context: "Settings" });
    }
  }

  async openTtsFileDialog(): Promise<void> {
    try {
      const selected = await this.settingsService.openFileDialog(
        this.formState.local_tts_address || undefined
      );
      if (selected) {
        this.formState.local_tts_address = selected;
        this.store.updateLocalTtsAddress(selected);
        await this.onSettingChange();
      }
    } catch (error) {
      this.logger.error("Error opening TTS file dialog:", error, { context: "Settings" });
    }
  }

  async loadAvailableSttModels(): Promise<void> {
    if (!this.formState.default_stt_path) {
      try {
        this.formState.default_stt_path = await this.settingsService.getDefaultSttModelPath();
      } catch (error) {
        this.logger.error("Failed to load default STT model path:", error, { context: "Settings" });
        this.formState.default_stt_path = "";
      }
    }
    try {
      const models = await this.settingsService.listDirectory(this.formState.default_stt_path, "");
      this.formState.available_stt_models = models;
    } catch (error) {
      this.logger.error("Failed to load available STT models:", error, { context: "Settings" });
      this.formState.available_stt_models = [];
    }
  }

  async loadAvailableTtsModels(): Promise<void> {
    if (!this.formState.default_tts_path) {
      try {
        this.formState.default_tts_path = await this.settingsService.getDefaultTtsModelPath();
      } catch (error) {
        this.logger.error("Failed to load default TTS model path:", error, { context: "Settings" });
        this.formState.default_tts_path = "";
      }
    }
    try {
      const models = await this.settingsService.listDirectory(
        this.formState.default_tts_path,
        ".onnx"
      );
      this.formState.available_tts_models = models;
    } catch (error) {
      this.logger.error("Failed to load available TTS models:", error, { context: "Settings" });
      this.formState.available_tts_models = [];
    }
  }

  async onSttModelSelect(modelName: string): Promise<void> {
    if (this.formState.default_stt_path && modelName) {
      this.formState.current_model_path = `${this.formState.default_stt_path}/${modelName}`;
      await this.onModelPathChange();
    }
  }

  async onTtsModelSelect(modelName: string): Promise<void> {
    if (this.formState.default_tts_path && modelName) {
      this.formState.local_tts_address = `${this.formState.default_tts_path}/${modelName}`;
      this.store.updateLocalTtsAddress(this.formState.local_tts_address);
      await this.onSettingChange();
    }
  }
}
