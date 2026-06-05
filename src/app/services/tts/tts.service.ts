import { Injectable } from "@angular/core";
import { UnifiedStorageService } from "../core/unified-storage.service";
import { invoke } from "@tauri-apps/api/core";

export interface TTSOptions {
  voice?: string;
  speed?: number;
  language?: string;
}

@Injectable({ providedIn: "root" })
export class TtsService {
  private speaking = false;

  constructor(private unifiedStorage: UnifiedStorageService) {}

  async speak(text: string, options?: TTSOptions): Promise<void> {
    const provider = this.unifiedStorage.settings()?.selected_tts;

    if (!provider) {
      throw new Error("No TTS provider configured");
    }

    this.speaking = true;

    try {
      // Use backend TTS service
      await invoke("tts_speak", { text, options });
    } catch (error) {
      console.error("[TtsService] Speak failed:", error);
      throw error;
    } finally {
      this.speaking = false;
    }
  }

  async stop(): Promise<void> {
    try {
      await invoke("tts_stop");
      this.speaking = false;
    } catch (error) {
      console.error("[TtsService] Stop failed:", error);
    }
  }

  async playAudioFile(filePath: string): Promise<void> {
    try {
      await invoke("play_audio_file", { filePath });
    } catch (error) {
      console.error("[TtsService] Play audio file failed:", error);
      throw error;
    }
  }

  isSpeaking(): boolean {
    return this.speaking;
  }
}
