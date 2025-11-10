/* sys lib */
import { Component, OnInit } from "@angular/core";
import { CommonModule } from "@angular/common";
import { FormsModule } from "@angular/forms";

/* materials */
import { MatFormFieldModule } from "@angular/material/form-field";
import { MatSelectModule } from "@angular/material/select";
import { MatTabsModule } from "@angular/material/tabs";
import { MatInputModule } from "@angular/material/input";
import { MatIconModule } from "@angular/material/icon";
import { MatButtonModule } from "@angular/material/button";

/* models */
import { Response } from "@models/response.model";
import { LocalModel } from "@models/setting.model";

/* services */
import { ThemeService } from "@services/theme.service";
import { VoiceService } from "@services/voice.service";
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
  ],
  templateUrl: "./settings.view.html",
})
export class Settings implements OnInit {
  currentTheme: "light" | "dark" = "light";

  availableAIs: string[] = ["Google Gemini", "LM Studio", "Ollama"];
  selectedAI: string = this.availableAIs[0];
  selectedAIIndex: number = 0;

  availableVlms: string[] = ["Google Gemini", "LM Studio"];
  selectedVlm: string = this.availableVlms[0];
  selectedVlmIndex: number = 0;

  availableTTSs: string[] = ["Google TTS", "Local TTS", "Character AI"];
  selectedTTS: string = this.availableTTSs[0];
  selectedTTSIndex: number = 0;

  availableSTTs: string[] = ["Google STT", "Local STT"];
  selectedSTT: string = this.availableSTTs[0];
  selectedSTTIndex: number = 0;

  googleGeminiApiKey: string = "";
  vlmGoogleGeminiApiKey: string = "";
  lmStudioAddress: string = "";
  vlmLmStudioAddress: string = "";
  ollamaAddress: string = "";
  selectedOllamaModel: string = "";
  availableOllamaModels: string[] = [];

  googleTtsApiKey: string = "";
  localTtsAddress: string = "";
  characterAiTtsUserToken: string = "";
  characterAiTtsCharacterId: string = "";

  localSttModels: LocalModel[] = [];
  newModelLanguage: string = "English";
  newModelPath: string = "";

  selectedVoiceLanguage: string = "English";
  currentModelPath: string = "";
  wakeWord: string = "ella";
  listeningTimeoutSeconds: number = 30;

  constructor(
    private themeService: ThemeService,
    private voiceService: VoiceService,
    private settingsService: SettingsService
  ) {}

  ngOnInit(): void {
    this.currentTheme = this.themeService.getCurrentTheme();
    this.loadSettingsFromBackend();
  }

  async loadSettingsFromBackend(): Promise<void> {
    const settings = await this.settingsService.loadSettings();
    this.currentTheme = settings.currentTheme;
    this.selectedAI = settings.selectedAI;
    this.selectedVlm = settings.selectedVlm || this.availableVlms[0];
    this.selectedTTS = settings.selectedTTS;
    this.selectedSTT = settings.selectedSTT || this.availableSTTs[0];
    this.selectedVoiceLanguage = settings.selectedVoiceLanguage;
    this.googleGeminiApiKey = settings.googleGeminiApiKey;
    this.vlmGoogleGeminiApiKey = settings.vlmGoogleGeminiApiKey;
    this.lmStudioAddress = settings.lmStudioAddress;
    this.vlmLmStudioAddress = settings.vlmLmStudioAddress;
    this.ollamaAddress = settings.ollamaAddress;
    this.selectedOllamaModel = settings.selectedOllamaModel || "";
    this.googleTtsApiKey = settings.googleTtsApiKey;
    this.localTtsAddress = settings.localTtsAddress;
    this.characterAiTtsUserToken = settings.characterAiTtsUserToken;
    this.characterAiTtsCharacterId = settings.characterAiTtsCharacterId;
    this.localSttModels = settings.localSttModels || [];
    this.currentModelPath = this.getCurrentLocalModelPath() || "";
    this.wakeWord = settings.wakeWord;
    this.listeningTimeoutSeconds = settings.listeningTimeoutSeconds;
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
      this.selectedTTS = this.availableSTTs[0];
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
    console.log("Selected AI:", this.selectedAI);
  }

  async onVlmChange(): Promise<void> {
    this.selectedVlm = this.availableVlms[this.selectedVlmIndex];
    await this.sendSettingsToBackend();
    console.log("Selected VLM:", this.selectedVlm);
  }

  async onTTSChange(): Promise<void> {
    this.selectedTTS = this.availableTTSs[this.selectedTTSIndex];
    await this.sendSettingsToBackend();
    console.log("Selected TTS:", this.selectedTTS);
  }

  async onSTTChange(): Promise<void> {
    this.selectedSTT = this.availableSTTs[this.selectedSTTIndex];
    await this.sendSettingsToBackend();
    console.log("Selected STT:", this.selectedSTT);
  }

  async onVoiceLanguageChange(): Promise<void> {
    this.currentModelPath = this.getCurrentLocalModelPath() || "";
    await this.sendSettingsToBackend();
    console.log("Voice language set to:", this.selectedVoiceLanguage);
  }

  async onSettingChange(): Promise<void> {
    await this.sendSettingsToBackend();
    console.log("Settings updated successfully");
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
    return this.settingsService.saveSettings({
      currentTheme: this.currentTheme,
      selectedAI: this.selectedAI,
      selectedVlm: this.selectedVlm,
      selectedTTS: this.selectedTTS,
      selectedSTT: this.selectedSTT,
      selectedVoiceLanguage: this.selectedVoiceLanguage,
      googleGeminiApiKey: this.googleGeminiApiKey,
      vlmGoogleGeminiApiKey: this.vlmGoogleGeminiApiKey,
      lmStudioAddress: this.lmStudioAddress,
      vlmLmStudioAddress: this.vlmLmStudioAddress,
      ollamaAddress: this.ollamaAddress,
      selectedOllamaModel: this.selectedOllamaModel,
      googleTtsApiKey: this.googleTtsApiKey,
      localTtsAddress: this.localTtsAddress,
      characterAiTtsUserToken: this.characterAiTtsUserToken,
      characterAiTtsCharacterId: this.characterAiTtsCharacterId,
      localSttModels: this.localSttModels,
      wakeWord: this.wakeWord,
      listeningTimeoutSeconds: this.listeningTimeoutSeconds,
    });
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
}
