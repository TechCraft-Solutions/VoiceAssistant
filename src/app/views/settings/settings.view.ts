/* sys lib */
import { Component, OnInit, ChangeDetectorRef } from "@angular/core";
import { CommonModule } from "@angular/common";
import { FormsModule } from "@angular/forms";

/* materials */
import { MatFormFieldModule } from "@angular/material/form-field";
import { MatSelectModule } from "@angular/material/select";
import { MatTabsModule } from "@angular/material/tabs";
import { MatInputModule } from "@angular/material/input";
import { MatIconModule } from "@angular/material/icon";
import { MatButtonModule } from "@angular/material/button";
import { MatExpansionModule } from "@angular/material/expansion";
import { MatSlideToggleModule } from "@angular/material/slide-toggle";

/* models */
import { Response } from "@models/response.model";
import { LocalModel } from "@models/setting.model";

/* services */
import { ThemeService } from "@services/theme.service";
import { SettingsService } from "@services/settings.service";

@Component({
  selector: "app-settings",
  standalone: true,
  imports: [
    CommonModule,
    FormsModule,
    MatFormFieldModule,
    MatSelectModule,
    MatTabsModule,
    MatInputModule,
    MatIconModule,
    MatButtonModule,
    MatExpansionModule,
    MatSlideToggleModule,
  ],
  templateUrl: "./settings.view.html",
})
export class Settings implements OnInit {
  currentTheme: "light" | "dark" = "light";

  availableAIs: string[] = [
    "OpenAI GPT",
    "Google Gemini",
    "Anthropic Claude",
    "Grok",
    "Deepseek",
    "Qwen",
    "LM Studio",
    "Ollama",
  ];
  selectedAI: string = this.availableAIs[0];
  selectedAIIndex: number = 0;

  availableVlms: string[] = ["Google Gemini", "LM Studio"];
  selectedVlm: string = this.availableVlms[0];
  selectedVlmIndex: number = 0;

  availableTTSs: string[] = ["Google TTS", "Local TTS"];
  selectedTTS: string = this.availableTTSs[0];
  selectedTTSIndex: number = 0;

  availableSTTs: string[] = ["Google STT", "Local STT", "Tauri STT"];
  selectedSTT: string = this.availableSTTs[0];
  selectedSTTIndex: number = 0;

  googleGeminiApiKey: string = "";
  vlmGoogleGeminiApiKey: string = "";
  openAiApiKey: string = "";
  anthropicApiKey: string = "";
  grokApiKey: string = "";
  deepseekApiKey: string = "";
  qwenApiKey: string = "";
  lmStudioAddress: string = "";
  vlmLmStudioAddress: string = "";
  ollamaAddress: string = "";
  selectedOllamaModel: string = "";
  availableOllamaModels: string[] = [];

  googleTtsApiKey: string = "";
  localTtsAddress: string = "";

  localSttModels: LocalModel[] = [];
  newModelLanguage: string = "English";
  newModelPath: string = "";

  selectedVoiceLanguage: string = "English";
  currentModelPath: string = "";
  wakeWord: string = "ella";
  listeningTimeoutSeconds: number = 30;
  listenToAppAudio: boolean = false;
  listeningMode: "microphone" | "microphone_apps" | "apps_only" = "microphone";
  characterWindowEnabled: boolean = false;
  debugWindowEnabled: boolean = false;
  tauriSttUseDevice: string = "";
  availableTauriSttInputDevices: string[] = [];

  private stateChangeListener: ((key: string, value: boolean) => void) | null = null;
  private settingsChangeListener: ((settings: any) => void) | null = null;

  constructor(
    private themeService: ThemeService,
    private settingsService: SettingsService,
    private cdr: ChangeDetectorRef
  ) {}

  async ngOnInit(): Promise<void> {
    this.currentTheme = this.themeService.getCurrentTheme();
    await this.loadSettingsFromBackend();
    await this.loadTauriSttInputDevices();
    await this.startSettingsSubscription();
  }

  async startSettingsSubscription(): Promise<void> {
    this.stateChangeListener = (key: string, value: boolean) => {
      if (key === "characterWindowEnabled") {
        this.characterWindowEnabled = value;
      } else if (key === "debugWindowEnabled") {
        this.debugWindowEnabled = value;
      }
      this.cdr.detectChanges();
    };

    this.settingsChangeListener = (settings: any) => {
      if (settings && typeof settings === "object") {
        this.debugWindowEnabled = settings.debugWindowEnabled || false;
        this.characterWindowEnabled = settings.characterWindowEnabled || false;
        this.cdr.detectChanges();
      }
    };

    this.settingsService.addStateChangeListener(this.stateChangeListener);
    this.settingsService.addSettingsChangeListener(this.settingsChangeListener);

    await this.settingsService.listenersWindows();
  }

  ngOnDestroy(): void {
    if (this.stateChangeListener) {
      this.settingsService.removeStateChangeListener(this.stateChangeListener);
    }

    if (this.settingsChangeListener) {
      this.settingsService.removeSettingsChangeListener(this.settingsChangeListener);
    }
  }

  async loadSettingsFromBackend(): Promise<void> {
    const settings = await this.settingsService.loadSettings();
    this.currentTheme = settings.currentTheme;
    this.selectedAI = settings.selectedAI;
    this.selectedVlm = settings.selectedVlm || this.availableVlms[0];
    this.selectedTTS = settings.selectedTTS;
    this.selectedSTT = settings.selectedSTT || this.availableSTTs[0];
    this.selectedVoiceLanguage = settings.selectedVoiceLanguage;
    this.openAiApiKey = settings.openAiApiKey;
    this.googleGeminiApiKey = settings.googleGeminiApiKey;
    this.anthropicApiKey = settings.anthropicApiKey;
    this.grokApiKey = settings.grokApiKey;
    this.deepseekApiKey = settings.deepseekApiKey;
    this.qwenApiKey = settings.qwenApiKey;
    this.lmStudioAddress = settings.lmStudioAddress;
    this.vlmLmStudioAddress = settings.vlmLmStudioAddress;
    this.ollamaAddress = settings.ollamaAddress;
    this.selectedOllamaModel = settings.selectedOllamaModel || "";
    this.localTtsAddress = settings.localTtsAddress;
    this.localSttModels = settings.localSttModels || [];
    this.currentModelPath = this.getCurrentLocalModelPath() || "";
    this.wakeWord = settings.wakeWord;
    this.listeningTimeoutSeconds = settings.listeningTimeoutSeconds;
    this.listenToAppAudio = settings.listenToAppAudio;
    this.listeningMode = settings.listeningMode || "microphone";
    this.characterWindowEnabled = settings.characterWindowEnabled;
    this.debugWindowEnabled = settings.debugWindowEnabled || false;
    this.tauriSttUseDevice = settings.tauriSttUseDevice || "";

    this.themeService.initializeTheme(settings.currentTheme);
    this.currentTheme = settings.currentTheme;

    this.updateIndices();
    await this.loadOllamaModels();
  }

  updateIndices(): void {
    this.selectedAIIndex = this.availableAIs.indexOf(this.selectedAI);
    if (this.selectedAIIndex === -1) {
      this.selectedAIIndex = 0;
      this.selectedAI = this.availableAIs[0];
    }
    this.selectedVlmIndex = this.availableVlms.indexOf(this.selectedVlm);
    if (this.selectedVlmIndex === -1) {
      this.selectedVlmIndex = 0;
      this.selectedVlm = this.availableVlms[0];
    }
    this.selectedTTSIndex = this.availableTTSs.indexOf(this.selectedTTS);
    if (this.selectedTTSIndex === -1) {
      this.selectedTTSIndex = 0;
      this.selectedTTS = this.availableTTSs[0];
    }
    this.selectedSTTIndex = this.availableSTTs.indexOf(this.selectedSTT);
    if (this.selectedSTTIndex === -1) {
      this.selectedSTTIndex = 0;
      this.selectedSTT = this.availableSTTs[0];
    }
  }

  async loadTauriSttInputDevices(): Promise<void> {
    try {
      this.availableTauriSttInputDevices = await this.settingsService.getTauriSttInputDevices();
    } catch (error) {
      console.error("Failed to load Tauri STT input devices:", error);
      this.availableTauriSttInputDevices = [];
    }
  }

  async toggleTheme(): Promise<void> {
    this.themeService.toggleTheme();
    this.currentTheme = this.themeService.getCurrentTheme();
    await this.sendSettingsToBackend();
  }

  async onAIChange(): Promise<void> {
    this.selectedAI = this.availableAIs[this.selectedAIIndex];
    await this.sendSettingsToBackend();
  }

  async onVlmChange(): Promise<void> {
    this.selectedVlm = this.availableVlms[this.selectedVlmIndex];
    await this.sendSettingsToBackend();
  }

  async onTTSChange(): Promise<void> {
    this.selectedTTS = this.availableTTSs[this.selectedTTSIndex];
    await this.sendSettingsToBackend();
  }

  async onSTTChange(): Promise<void> {
    this.selectedSTT = this.availableSTTs[this.selectedSTTIndex];
    await this.sendSettingsToBackend();
  }

  async onVoiceLanguageChange(): Promise<void> {
    this.currentModelPath = this.getCurrentLocalModelPath() || "";
    await this.sendSettingsToBackend();
  }

  async onSettingChange(): Promise<void> {
    await this.sendSettingsToBackend();
  }

  async loadOllamaModels(): Promise<void> {
    try {
      this.availableOllamaModels = await this.settingsService.getOllamaAvailableModels();
    } catch (error) {
      console.error("Failed to load Ollama models:", error);
      this.availableOllamaModels = [];
    }
  }

  getCurrentLocalModelPath(): string | null {
    const model = this.localSttModels.find((m) => m.language === this.selectedVoiceLanguage);
    return model ? model.path : null;
  }

  async onModelPathChange(): Promise<void> {
    if (this.selectedVoiceLanguage && this.currentModelPath) {
      const existingIndex = this.localSttModels.findIndex(
        (m) => m.language === this.selectedVoiceLanguage
      );
      if (existingIndex >= 0) {
        this.localSttModels[existingIndex].path = this.currentModelPath;
      } else {
        this.localSttModels.push({
          language: this.selectedVoiceLanguage,
          path: this.currentModelPath,
        });
      }
      await this.onSettingChange();
    }
  }

  async sendSettingsToBackend(): Promise<Response> {
    const settingsResponse = this.settingsService.saveSettings({
      currentTheme: this.currentTheme,
      selectedAI: this.selectedAI,
      selectedVlm: this.selectedVlm,
      selectedTTS: this.selectedTTS,
      selectedSTT: this.selectedSTT,
      selectedVoiceLanguage: this.selectedVoiceLanguage,
      openAiApiKey: this.openAiApiKey,
      googleGeminiApiKey: this.googleGeminiApiKey,
      anthropicApiKey: this.anthropicApiKey,
      grokApiKey: this.grokApiKey,
      deepseekApiKey: this.deepseekApiKey,
      qwenApiKey: this.qwenApiKey,
      lmStudioAddress: this.lmStudioAddress,
      vlmLmStudioAddress: this.vlmLmStudioAddress,
      ollamaAddress: this.ollamaAddress,
      selectedOllamaModel: this.selectedOllamaModel,
      localTtsAddress: this.localTtsAddress,
      localSttModels: this.localSttModels,
      wakeWord: this.wakeWord,
      listeningTimeoutSeconds: this.listeningTimeoutSeconds,
      listenToAppAudio: this.listenToAppAudio,
      listeningMode: this.listeningMode,
      appAudioWhitelist: [],
      characterWindowEnabled: this.characterWindowEnabled,
      debugWindowEnabled: this.debugWindowEnabled,
      tauriSttUseDevice: this.tauriSttUseDevice,
    });

    if ((window as any).__TAURI__) {
      const { emit } = await import("@tauri-apps/api/event");
      const settings = await this.settingsService.loadSettings();
      await emit("settings-changed", settings);
    }

    return settingsResponse;
  }

  async openFolderDialog(): Promise<void> {
    try {
      const selected = await this.settingsService.openFolderDialog(
        this.currentModelPath || undefined
      );
      if (selected) {
        this.currentModelPath = selected;
        this.onModelPathChange();
      }
    } catch (error) {
      console.error("Error opening folder dialog:", error);
    }
  }

  async openTtsFileDialog(): Promise<void> {
    try {
      const selected = await this.settingsService.openFileDialog(this.localTtsAddress || undefined);
      if (selected) {
        this.localTtsAddress = selected;
        await this.onSettingChange();
      }
    } catch (error) {
      console.error("Error opening TTS file dialog:", error);
    }
  }
}
