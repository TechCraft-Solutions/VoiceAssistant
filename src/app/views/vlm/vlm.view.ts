/* sys lib */
import { CommonModule, DatePipe } from "@angular/common";
import { Component, OnInit, OnDestroy, ChangeDetectionStrategy, inject } from "@angular/core";
import { FormsModule } from "@angular/forms";

/* materials */
import { MatIconModule } from "@angular/material/icon";

/* models */
import { WindowInfo } from "@models/app-selector.model";

/* services */
import { VlmService } from "@services/vlm/vlm.service";
import { VoiceService } from "@services/voice.service";
import { SettingsService } from "@services/settings.service";
import { LoggingService } from "@services/logging.service";
import { getLoggingService } from "@tauri-apps/logger";

/* components */
import { ButtonComponent } from "@components/ui/button/button.component";

@Component({
  selector: "app-vlm",
  standalone: true,
  imports: [CommonModule, DatePipe, MatIconModule, FormsModule, ButtonComponent],
  templateUrl: "./vlm.view.html",
  providers: [VlmService, VoiceService, SettingsService],
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class VlmView implements OnInit, OnDestroy {
  isListening: boolean = false;
  isProcessing: boolean = false;
  vlmResponse: string | null = null;
  wake_word: string = "Ella";
  windows: WindowInfo[] = [];
  selectedCaptureMode: "screen" | "window" = "screen";
  selectedWindowId: number | null = null;
  lastScreenshot: string | null = null;
  captureTime: Date | null = null;
  private logger = getLoggingService();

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
        this.logger.error("Failed to load VLM state", e, { context: "VlmView" });
      }
    }
  }

  async loadSettings(): Promise<void> {
    try {
      const settings = await this.settingsService.loadSettings();
      this.wake_word = settings.wake_word || "Ella";
    } catch (error) {
      this.logger.error("Failed to load settings", error, { context: "VlmView" });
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
      this.logger.error("Failed to load windows", error, { context: "VlmView" });
      this.vlmResponse = `Error loading windows: ${error}`;
    } finally {
      this.isProcessing = false;
    }
  }

  async startVlmMode(): Promise<void> {
    try {
      this.isProcessing = true;

      await this.vlmService.startVlmRecognition(
        this.selectedCaptureMode === "window" ? this.selectedWindowId : null,
        this.selectedCaptureMode
      );
      this.isListening = true;
      this.vlmResponse = `VLM mode started. Say the wake word "${this.wake_word}" to begin.`;
    } catch (error) {
      this.logger.error("Failed to start VLM mode", error, { context: "VlmView" });
      this.vlmResponse = `Error starting VLM mode: ${error}`;
    } finally {
      this.isProcessing = false;
      this.saveState();
    }
  }

  async stopVlmMode(): Promise<void> {
    try {
      this.isProcessing = true;
      await this.vlmService.stopVlmRecognition();
      this.isListening = false;
      this.vlmResponse = "VLM mode stopped.";
    } catch (error) {
      this.logger.error("Failed to stop VLM mode", error, { context: "VlmView" });
      this.vlmResponse = `Error stopping VLM mode: ${error}`;
    } finally {
      this.isProcessing = false;
      this.saveState();
    }
  }

  selectCaptureMode(mode: "screen" | "window"): void {
    this.onCaptureModeChange(mode);
  }

  selectWindow(id: number): void {
    this.selectedWindowId = id;
    this.saveState();
  }

  onCaptureModeChange(mode: string): void {
    const selectedMode: "screen" | "window" = mode as "screen" | "window";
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
      } catch (error) {
        this.logger.error("Failed to stop VLM mode on component destruction", error, { context: "VlmView" });
      }
    }
  }
}
