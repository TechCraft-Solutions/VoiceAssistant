import { Injectable } from "@angular/core";
import { UnifiedStorageService } from "../core/unified-storage.service";

export interface STTOptions {
  language?: string;
}

@Injectable({ providedIn: "root" })
export class SttService {
  constructor(private unifiedStorage: UnifiedStorageService) {}

  async recognize(audioData: ArrayBuffer, options?: STTOptions): Promise<string> {
    const provider = this.unifiedStorage.settings()?.selected_stt;

    if (!provider) {
      throw new Error("No STT provider configured");
    }

    // Use backend STT service
    const { invoke } = await import("@tauri-apps/api/core");

    try {
      return await invoke<string>("stt_recognize", {
        audioData: Array.from(new Uint8Array(audioData)),
        options,
      });
    } catch (error) {
      console.error("[SttService] Recognize failed:", error);
      throw error;
    }
  }

  async startListening(): Promise<void> {
    const { invoke } = await import("@tauri-apps/api/core");
    try {
      await invoke("start_voice_recognition");
    } catch (error) {
      console.error("[SttService] Start listening failed:", error);
      throw error;
    }
  }

  async stopListening(): Promise<void> {
    const { invoke } = await import("@tauri-apps/api/core");
    try {
      await invoke("stop_voice_recognition");
    } catch (error) {
      console.error("[SttService] Stop listening failed:", error);
    }
  }

  async getInputDevices(): Promise<string[]> {
    const { invoke } = await import("@tauri-apps/api/core");
    try {
      return await invoke<string[]>("get_input_devices");
    } catch (error) {
      console.error("[SttService] Get input devices failed:", error);
      return [];
    }
  }
}
