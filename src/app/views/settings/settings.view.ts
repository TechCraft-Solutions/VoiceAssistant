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

/* models */
import { Response } from "@models/response.model";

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
  ],
  templateUrl: "./settings.view.html",
})
export class Settings implements OnInit {
  currentTheme: "light" | "dark" = "light";
  availableAIs: string[] = ["Google Gemini", "LM Studio", "Ollama"];
  selectedAI: string = this.availableAIs[0];
  selectedAIIndex: number = 0;

  availableTTSs: string[] = ["Google TTS", "Local TTS", "Character AI"];
  selectedTTS: string = this.availableTTSs[0];
  selectedTTSIndex: number = 0;

  googleGeminiApiKey: string = "";
  lmStudioAddress: string = "";
  ollamaAddress: string = "";
  selectedOllamaModel: string = "";
  availableOllamaModels: string[] = [];

  googleTtsApiKey: string = "";
  localTtsAddress: string = "";
  characterAiTtsUserToken: string = "";
  characterAiTtsCharacterId: string = "";

  selectedVoiceLanguage: string = "English";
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
    this.selectedTTS = settings.selectedTTS;
    this.googleGeminiApiKey = settings.googleGeminiApiKey;
    this.lmStudioAddress = settings.lmStudioAddress;
    this.ollamaAddress = settings.ollamaAddress;
    this.selectedOllamaModel = settings.selectedOllamaModel || "";
    this.googleTtsApiKey = settings.googleTtsApiKey;
    this.localTtsAddress = settings.localTtsAddress;
    this.characterAiTtsUserToken = settings.characterAiTtsUserToken;
    this.characterAiTtsCharacterId = settings.characterAiTtsCharacterId;
    this.selectedVoiceLanguage = settings.selectedVoiceLanguage;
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
    this.selectedTTSIndex = this.availableTTSs.indexOf(this.selectedTTS);
    if (this.selectedTTSIndex === -1) {
      this.selectedTTSIndex = 0;
      this.selectedTTS = this.availableTTSs[0];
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

  async onTTSChange(): Promise<void> {
    this.selectedTTS = this.availableTTSs[this.selectedTTSIndex];
    await this.sendSettingsToBackend();
    console.log("Selected TTS:", this.selectedTTS);
  }

  async onVoiceLanguageChange(): Promise<void> {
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
      console.log("Available Ollama models:", this.availableOllamaModels);
    } catch (error) {
      console.error("Failed to load Ollama models:", error);
      this.availableOllamaModels = [];
    }
  }

  async sendSettingsToBackend(): Promise<Response> {
    return this.settingsService.saveSettings({
      currentTheme: this.currentTheme,
      selectedAI: this.selectedAI,
      selectedTTS: this.selectedTTS,
      googleGeminiApiKey: this.googleGeminiApiKey,
      lmStudioAddress: this.lmStudioAddress,
      ollamaAddress: this.ollamaAddress,
      selectedOllamaModel: this.selectedOllamaModel,
      googleTtsApiKey: this.googleTtsApiKey,
      localTtsAddress: this.localTtsAddress,
      characterAiTtsUserToken: this.characterAiTtsUserToken,
      characterAiTtsCharacterId: this.characterAiTtsCharacterId,
      selectedVoiceLanguage: this.selectedVoiceLanguage,
      wakeWord: this.wakeWord,
      listeningTimeoutSeconds: this.listeningTimeoutSeconds,
    });
  }
}
