/* sys lib */
import { CommonModule } from "@angular/common";
import { Component, OnInit } from "@angular/core";
import { invoke } from "@tauri-apps/api/core";

/* materials */
import { MatIconModule } from "@angular/material/icon";

/* models */
import { Response } from "@models/response.model";
import { SettingsData } from "@models/setting.model";

@Component({
  selector: "app-vlm",
  standalone: true,
  imports: [CommonModule, MatIconModule],
  templateUrl: "./vlm.view.html",
})
export class VlmView implements OnInit {
  screenshotData: string | null = null;
  isListening: boolean = false;
  isProcessing: boolean = false;
  vlmResponse: string | null = null;
  wakeWord: string = "Ella";

  async ngOnInit() {
    await this.loadSettings();
  }

  async loadSettings(): Promise<void> {
    try {
      const response: Response<SettingsData> = await invoke("loadSettings");
      if (response.status == "success") {
        this.wakeWord = response.data.wakeWord || "Ella";
      }
    } catch (error) {
      console.error("Error loading settings:", error);
    }
  }

  async captureScreen(): Promise<void> {
    try {
      this.isProcessing = true;
      const response: any = await invoke("captureScreen");
      this.screenshotData = response.data;
      this.vlmResponse = "Screen captured successfully!";
    } catch (error) {
      console.error("Error capturing screen:", error);
      this.vlmResponse = `Error capturing screen: ${error}`;
    } finally {
      this.isProcessing = false;
    }
  }

  async startVlmMode(): Promise<void> {
    try {
      this.isProcessing = true;
      await invoke("switchToVlmMode");
      await invoke("startVoiceRecognition");
      this.isListening = true;
      this.vlmResponse = `VLM mode started. Say the wake word "${this.wakeWord}" to begin.`;
    } catch (error) {
      console.error("Error starting VLM mode:", error);
      this.vlmResponse = `Error starting VLM mode: ${error}`;
    } finally {
      this.isProcessing = false;
    }
  }

  async stopVlmMode(): Promise<void> {
    try {
      this.isProcessing = true;
      await invoke("stopVoiceRecognition");
      this.isListening = false;
      this.vlmResponse = "VLM mode stopped.";
    } catch (error) {
      console.error("Error stopping VLM mode:", error);
      this.vlmResponse = `Error stopping VLM mode: ${error}`;
    } finally {
      this.isProcessing = false;
    }
  }
}
