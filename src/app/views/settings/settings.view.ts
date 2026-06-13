/* sys lib */
import { Component, OnInit, ChangeDetectorRef, ChangeDetectionStrategy } from "@angular/core";
import { CommonModule } from "@angular/common";
import { FormsModule } from "@angular/forms";

/* materials */
import { MatIconModule } from "@angular/material/icon";

/* models */
import { Response } from "@models/generated/response.model";
import { SettingsLocalModel } from "@models/generated/settings.model";
import { VoskModelInfo, VoskModelStatus } from "./form-state";

/* services */
import { ThemeService } from "@services/theme.service";
import { SettingsService } from "@services/settings.service";
import { BackendSyncService } from "./backend-sync.service";
import { LoggingService } from "@services/logging.service";

/* components */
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
  currentTheme: "light" | "dark" = "light";

  formState: SettingsFormState = createInitialFormState();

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

  private backendSync: BackendSyncService;
  private settingsChangeListener: ((settings: any) => void) | null = null;
  private logger: LoggingService;

  constructor(
    private themeService: ThemeService,
    private settingsService: SettingsService,
    private cdr: ChangeDetectorRef,
    logger: LoggingService
  ) {
    this.logger = logger;
    this.backendSync = new BackendSyncService(this.settingsService, this.themeService);
  }

  get available_ais(): string[] {
    return this.formState.available_ais;
  }
  get available_vlms(): string[] {
    return this.formState.available_vlms;
  }
  get available_ttss(): string[] {
    return this.formState.available_ttss;
  }
  get available_stts(): string[] {
    return this.formState.available_stts;
  }

  get selected_ai_index(): number {
    return this.formState.selected_ai_index;
  }
  set selected_ai_index(v: number) {
    this.formState.selected_ai_index = v;
  }
  get selected_vlm_index(): number {
    return this.formState.selected_vlm_index;
  }
  set selected_vlm_index(v: number) {
    this.formState.selected_vlm_index = v;
  }
  get selected_tts_index(): number {
    return this.formState.selected_tts_index;
  }
  set selected_tts_index(v: number) {
    this.formState.selected_tts_index = v;
  }
  get selected_stt_index(): number {
    return this.formState.selected_stt_index;
  }
  set selected_stt_index(v: number) {
    this.formState.selected_stt_index = v;
  }

  get selected_ai(): string {
    return this.formState.selected_ai;
  }
  set selected_ai(v: string) {
    this.formState.selected_ai = v;
  }
  get selected_vlm(): string {
    return this.formState.selected_vlm;
  }
  set selected_vlm(v: string) {
    this.formState.selected_vlm = v;
  }
  get selected_tts(): string {
    return this.formState.selected_tts;
  }
  set selected_tts(v: string) {
    this.formState.selected_tts = v;
  }
  get selected_stt(): string {
    return this.formState.selected_stt;
  }
  set selected_stt(v: string) {
    this.formState.selected_stt = v;
  }

  get open_ai_api_key(): string {
    return this.formState.open_ai_api_key;
  }
  set open_ai_api_key(v: string) {
    this.formState.open_ai_api_key = v;
  }
  get google_gemini_api_key(): string {
    return this.formState.google_gemini_api_key;
  }
  set google_gemini_api_key(v: string) {
    this.formState.google_gemini_api_key = v;
  }
  get anthropic_api_key(): string {
    return this.formState.anthropic_api_key;
  }
  set anthropic_api_key(v: string) {
    this.formState.anthropic_api_key = v;
  }
  get grok_api_key(): string {
    return this.formState.grok_api_key;
  }
  set grok_api_key(v: string) {
    this.formState.grok_api_key = v;
  }
  get deepseek_api_key(): string {
    return this.formState.deepseek_api_key;
  }
  set deepseek_api_key(v: string) {
    this.formState.deepseek_api_key = v;
  }
  get qwen_api_key(): string {
    return this.formState.qwen_api_key;
  }
  set qwen_api_key(v: string) {
    this.formState.qwen_api_key = v;
  }
  get lm_studio_address(): string {
    return this.formState.lm_studio_address;
  }
  set lm_studio_address(v: string) {
    this.formState.lm_studio_address = v;
  }
  get vlm_lm_studio_address(): string {
    return this.formState.vlm_lm_studio_address;
  }
  set vlm_lm_studio_address(v: string) {
    this.formState.vlm_lm_studio_address = v;
  }
  get ollama_address(): string {
    return this.formState.ollama_address;
  }
  set ollama_address(v: string) {
    this.formState.ollama_address = v;
  }
  get selected_ollama_model(): string {
    return this.formState.selected_ollama_model;
  }
  set selected_ollama_model(v: string) {
    this.formState.selected_ollama_model = v;
  }
  get available_ollama_models(): string[] {
    return this.formState.available_ollama_models;
  }
  set available_ollama_models(v: string[]) {
    this.formState.available_ollama_models = v;
  }

  get local_tts_address(): string {
    return this.formState.local_tts_address;
  }
  set local_tts_address(v: string) {
    this.formState.local_tts_address = v;
  }

  get local_stt_models(): SettingsLocalModel[] {
    return this.formState.local_stt_models;
  }
  set local_stt_models(v: SettingsLocalModel[]) {
    this.formState.local_stt_models = v;
  }
  get selected_voice_language(): string {
    return this.formState.selected_voice_language;
  }
  set selected_voice_language(v: string) {
    this.formState.selected_voice_language = v;
  }
  get current_model_path(): string {
    return this.formState.current_model_path;
  }
  set current_model_path(v: string) {
    this.formState.current_model_path = v;
  }
  get wake_word(): string {
    return this.formState.wake_word;
  }
  set wake_word(v: string) {
    this.formState.wake_word = v;
  }
  get listening_timeout_seconds(): number {
    return this.formState.listening_timeout_seconds;
  }
  set listening_timeout_seconds(v: number) {
    this.formState.listening_timeout_seconds = v;
  }
  get listen_to_app_audio(): boolean {
    return this.formState.listen_to_app_audio;
  }
  set listen_to_app_audio(v: boolean) {
    this.formState.listen_to_app_audio = v;
  }
  get listening_mode(): "microphone" | "microphone_apps" | "apps_only" {
    return this.formState.listening_mode;
  }
  set listening_mode(v: "microphone" | "microphone_apps" | "apps_only") {
    this.formState.listening_mode = v;
  }
  get character_window_enabled(): boolean {
    return this.formState.character_window_enabled;
  }
  set character_window_enabled(v: boolean) {
    this.formState.character_window_enabled = v;
  }
  get debug_window_enabled(): boolean {
    return this.formState.debug_window_enabled;
  }
  set debug_window_enabled(v: boolean) {
    this.formState.debug_window_enabled = v;
  }
  get tauri_stt_use_device(): string {
    return this.formState.tauri_stt_use_device;
  }
  set tauri_stt_use_device(v: string) {
    this.formState.tauri_stt_use_device = v;
  }
  get available_tauri_stt_input_devices(): string[] {
    return this.formState.available_tauri_stt_input_devices;
  }
  set available_tauri_stt_input_devices(v: string[]) {
    this.formState.available_tauri_stt_input_devices = v;
  }

  get available_stt_models(): string[] {
    return this.formState.available_stt_models;
  }
  set available_stt_models(v: string[]) {
    this.formState.available_stt_models = v;
  }

  get available_tts_models(): string[] {
    return this.formState.available_tts_models;
  }
  set available_tts_models(v: string[]) {
    this.formState.available_tts_models = v;
  }

  get default_stt_path(): string {
    return this.formState.default_stt_path;
  }
  set default_stt_path(v: string) {
    this.formState.default_stt_path = v;
  }

  get default_tts_path(): string {
    return this.formState.default_tts_path;
  }
  set default_tts_path(v: string) {
    this.formState.default_tts_path = v;
  }

  get local_stt_model_path(): string {
    return this.formState.local_stt_model_path;
  }
  set local_stt_model_path(v: string) {
    this.formState.local_stt_model_path = v;
  }

  get vosk_model_status(): { english: VoskModelStatus; russian: VoskModelStatus } {
    return this.formState.vosk_model_status;
  }
  set vosk_model_status(v: { english: VoskModelStatus; russian: VoskModelStatus }) {
    this.formState.vosk_model_status = v;
  }

  get vosk_model_download_progress(): number {
    return this.formState.vosk_model_download_progress;
  }
  set vosk_model_download_progress(v: number) {
    this.formState.vosk_model_download_progress = v;
  }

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

  onAccordionToggle(itemId: string): void {
    // Accordion handles its own state
  }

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
      this.logger.error("Failed to load Vosk model status:", "Settings", error);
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
      this.logger.error("Failed to download Vosk model:", "Settings", error);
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
    this.settingsChangeListener = (settings: any) => {
      if (settings && settings.current_theme) {
        this.themeService.setTheme(settings.current_theme);
      }
      if (settings && typeof settings === "object") {
        this.formState.debug_window_enabled = settings.debug_window_enabled || false;
        this.formState.character_window_enabled = settings.character_window_enabled || false;
        this.cdr.detectChanges();
      }
    };
    this.settingsService.addSettingsChangeListener(this.settingsChangeListener);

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
      this.logger.error("Failed to load Tauri STT input devices:", "Settings", error);
      this.formState.available_tauri_stt_input_devices = [];
    }
  }

  async toggleTheme(): Promise<void> {
    this.themeService.toggleTheme();
    this.currentTheme = this.themeService.getCurrentTheme();
    this.formState.current_theme = this.currentTheme;
    await this.sendSettingsToBackend();
  }

  async onAIChange(): Promise<void> {
    this.formState.selected_ai = this.formState.available_ais[this.formState.selected_ai_index];
    await this.sendSettingsToBackend();
  }

  async onVlmChange(): Promise<void> {
    this.formState.selected_vlm = this.formState.available_vlms[this.formState.selected_vlm_index];
    await this.sendSettingsToBackend();
  }

  async onTTSChange(): Promise<void> {
    this.formState.selected_tts = this.formState.available_ttss[this.formState.selected_tts_index];
    await this.sendSettingsToBackend();
  }

  async onSTTChange(): Promise<void> {
    this.formState.selected_stt = this.formState.available_stts[this.formState.selected_stt_index];
    await this.sendSettingsToBackend();
  }

  async onVoiceLanguageChange(): Promise<void> {
    this.formState.current_model_path =
      this.backendSync.getCurrentLocalModelPath(this.formState) || "";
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
      this.logger.error("Failed to load Ollama models:", "Settings", error);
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
      this.logger.error("Error opening folder dialog:", "Settings", error);
    }
  }

  async openTtsFileDialog(): Promise<void> {
    try {
      const selected = await this.settingsService.openFileDialog(
        this.formState.local_tts_address || undefined
      );
      if (selected) {
        this.formState.local_tts_address = selected;
        await this.onSettingChange();
      }
    } catch (error) {
      this.logger.error("Error opening TTS file dialog:", "Settings", error);
    }
  }

  async loadAvailableSttModels(): Promise<void> {
    if (!this.formState.default_stt_path) {
      try {
        this.formState.default_stt_path = await this.settingsService.getDefaultSttModelPath();
      } catch (error) {
        this.logger.error("Failed to load default STT model path:", "Settings", error);
        this.formState.default_stt_path = "";
      }
    }
    try {
      const models = await this.settingsService.listDirectory(this.formState.default_stt_path, "");
      this.formState.available_stt_models = models;
    } catch (error) {
      this.logger.error("Failed to load available STT models:", "Settings", error);
      this.formState.available_stt_models = [];
    }
  }

  async loadAvailableTtsModels(): Promise<void> {
    if (!this.formState.default_tts_path) {
      try {
        this.formState.default_tts_path = await this.settingsService.getDefaultTtsModelPath();
      } catch (error) {
        this.logger.error("Failed to load default TTS model path:", "Settings", error);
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
      this.logger.error("Failed to load available TTS models:", "Settings", error);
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
      await this.onSettingChange();
    }
  }
}
