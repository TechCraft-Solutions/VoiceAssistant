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

/* services */
import { ThemeService } from "@services/theme.service";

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

  googleTtsApiKey: string = "";
  localTtsAddress: string = "";
  characterAiTtsUserId: string = "";
  characterAiTtsCharacterId: string = "";

  constructor(private themeService: ThemeService) {}

  ngOnInit(): void {
    this.currentTheme = this.themeService.getCurrentTheme();
    this.loadSettings();
  }

  toggleTheme(): void {
    this.themeService.toggleTheme();
    this.currentTheme = this.themeService.getCurrentTheme();
  }

  loadSettings(): void {
    this.selectedAI = localStorage.getItem("selectedAI") || this.availableAIs[0];
    this.selectedAIIndex = this.availableAIs.indexOf(this.selectedAI);
    if (this.selectedAIIndex === -1) {
      this.selectedAIIndex = 0;
      this.selectedAI = this.availableAIs[0];
    }
    this.selectedTTS = localStorage.getItem("selectedTTS") || this.availableTTSs[0];
    this.selectedTTSIndex = this.availableTTSs.indexOf(this.selectedTTS);
    if (this.selectedTTSIndex === -1) {
      this.selectedTTSIndex = 0;
      this.selectedTTS = this.availableTTSs[0];
    }
    this.googleGeminiApiKey = localStorage.getItem("googleGeminiApiKey") || "";
    this.lmStudioAddress = localStorage.getItem("lmStudioAddress") || "";
    this.ollamaAddress = localStorage.getItem("ollamaAddress") || "";
    this.googleTtsApiKey = localStorage.getItem("googleTtsApiKey") || "";
    this.localTtsAddress = localStorage.getItem("localTtsAddress") || "";
    this.characterAiTtsUserId = localStorage.getItem("characterAiTtsUserId") || "";
    this.characterAiTtsCharacterId = localStorage.getItem("characterAiTtsCharacterId") || "";
  }

  saveSettings(): void {
    localStorage.setItem("selectedAI", this.selectedAI);
    localStorage.setItem("selectedTTS", this.selectedTTS);
    localStorage.setItem("googleGeminiApiKey", this.googleGeminiApiKey);
    localStorage.setItem("lmStudioAddress", this.lmStudioAddress);
    localStorage.setItem("ollamaAddress", this.ollamaAddress);
    localStorage.setItem("googleTtsApiKey", this.googleTtsApiKey);
    localStorage.setItem("localTtsAddress", this.localTtsAddress);
    localStorage.setItem("characterAiTtsUserId", this.characterAiTtsUserId);
    localStorage.setItem("characterAiTtsCharacterId", this.characterAiTtsCharacterId);
  }

  onAIChange(): void {
    this.selectedAI = this.availableAIs[this.selectedAIIndex];
    this.saveSettings();
    console.log("Selected AI:", this.selectedAI);
  }

  onTTSChange(): void {
    this.selectedTTS = this.availableTTSs[this.selectedTTSIndex];
    this.saveSettings();
    console.log("Selected TTS:", this.selectedTTS);
  }

  onSettingChange(): void {
    this.saveSettings();
  }
}
