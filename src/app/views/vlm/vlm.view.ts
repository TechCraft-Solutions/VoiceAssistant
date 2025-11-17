/* sys lib */
import { CommonModule } from "@angular/common";
import { Component, OnInit, OnDestroy } from "@angular/core";
import { FormsModule } from "@angular/forms";

/* materials */
import { MatIconModule } from "@angular/material/icon";
import { MatRadioModule } from "@angular/material/radio";
import { MatSelectModule } from "@angular/material/select";

/* models */
import { Response } from "@models/response.model";
import { SettingsData } from "@models/setting.model";

/* services */
import { VlmService } from "@services/vlm.service";
import { VoiceService } from "@services/voice.service";
import { SettingsService } from "@services/settings.service";

interface WindowInfo {
  id: number;
  title: string;
  app_name: string;
}

@Component({
  selector: "app-vlm",
  standalone: true,
  imports: [CommonModule, MatIconModule, MatRadioModule, MatSelectModule, FormsModule],
  templateUrl: "./vlm.view.html",
  providers: [VlmService, VoiceService, SettingsService],
})
export class VlmView implements OnInit, OnDestroy {
  isListening: boolean = false;
  isProcessing: boolean = false;
  vlmResponse: string | null = null;
  wakeWord: string = "Ella";
  windows: WindowInfo[] = [];
  selectedCaptureMode: "screen" | "window" = "screen";
  selectedWindowId: number | null = null;

  constructor(
    private vlmService: VlmService,
    private voiceService: VoiceService,
    private settingsService: SettingsService
  ) {}

  async ngOnInit() {
    await this.loadSettings();
    await this.loadWindows();
    this.loadState();
  }

  saveState(): void {
    const state = {
      selectedCaptureMode: this.selectedCaptureMode,
      selectedWindowId: this.selectedWindowId,
      isListening: this.isListening,
    };

    localStorage.setItem("vlmState", JSON.stringify(state));
  }

  loadState(): void {
    const savedState = localStorage.getItem("vlmState");
    if (savedState) {
      try {
        const state = JSON.parse(savedState);
        this.selectedCaptureMode = state.selectedCaptureMode || "screen";
        this.selectedWindowId = state.selectedWindowId || null;
        this.isListening = state.isListening || false;
      } catch (e) {
        console.error("Error loading VLM state:", e);
      }
    }
  }

  async loadSettings(): Promise<void> {
    try {
      const settings = await this.settingsService.loadSettings();
      this.wakeWord = settings.wakeWord || "Ella";
    } catch (error) {
      console.error("Error loading settings:", error);
    }
  }

  async loadWindows(): Promise<void> {
    try {
      this.isProcessing = true;
      const response = await this.vlmService.listWindows();
      if (response.status === "success") {
        this.windows = response.data;
        this.vlmResponse = "Windows loaded successfully!";
      } else {
        this.vlmResponse = `Error loading windows: ${response.message}`;
      }
    } catch (error) {
      console.error("Error loading windows:", error);
      this.vlmResponse = `Error loading windows: ${error}`;
    } finally {
      this.isProcessing = false;
    }
  }

  async startVlmMode(): Promise<void> {
    try {
      this.isProcessing = true;

      await this.vlmService.switchToVlmMode(
        this.selectedCaptureMode === "window" ? this.selectedWindowId : null,
        this.selectedCaptureMode
      );
      await this.voiceService.startVoiceRecognition();
      this.isListening = true;
      this.vlmResponse = `VLM mode started. Say the wake word "${this.wakeWord}" to begin.`;
    } catch (error) {
      console.error("Error starting VLM mode:", error);
      this.vlmResponse = `Error starting VLM mode: ${error}`;
    } finally {
      this.isProcessing = false;
      this.saveState();
    }
  }

  async stopVlmMode(): Promise<void> {
    try {
      this.isProcessing = true;
      await this.voiceService.stopVoiceRecognition();
      this.isListening = false;
      this.vlmResponse = "VLM mode stopped.";
    } catch (error) {
      console.error("Error stopping VLM mode:", error);
      this.vlmResponse = `Error stopping VLM mode: ${error}`;
    } finally {
      this.isProcessing = false;
      this.saveState();
    }
  }

  onCaptureModeChange(mode: any): void {
    const selectedMode: "screen" | "window" = mode.value || mode;
    this.selectedCaptureMode = selectedMode;
    if (selectedMode === "screen") {
      this.selectedWindowId = null;
    }
    this.vlmResponse = `Capture mode set to: ${selectedMode === "screen" ? "Entire Screen" : "Specific Window"}`;
    this.saveState();
  }

  async ngOnDestroy(): Promise<void> {
    if (this.isListening) {
      try {
        await this.voiceService.stopVoiceRecognition();
        this.isListening = false;
        console.log("VLM mode stopped due to component destruction");
      } catch (error) {
        console.error("Error stopping VLM mode on component destruction:", error);
      }
    }
  }
}
