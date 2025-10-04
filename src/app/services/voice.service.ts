/* sys lib */
import { Injectable } from "@angular/core";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { BehaviorSubject } from "rxjs";

/* models */
import { Response } from "@models/response.model";

@Injectable({
  providedIn: "root",
})
export class VoiceService {
  private isListening$$ = new BehaviorSubject<boolean>(false);
  isListening$ = this.isListening$$.asObservable();

  constructor() {
    this.setupListener();
  }

  private async setupListener() {
    await listen<{ isListening: boolean }>("VoskStateChanged", (event) => {
      this.isListening$$.next(event.payload.isListening);
    });

    await listen<string>("TtsConfirm", (event) => {
      console.log("TTS confirm:", event.payload);
      this.invokeSpeak(event.payload);
    });
  }

  async startVoiceRecognition(): Promise<Response> {
    try {
      const response: Response = await invoke("startVoiceRecognition");
      if (response.status === "success") {
        this.isListening$$.next(true);
      }
      return response;
    } catch (error) {
      console.error("Error starting voice recognition:", error);
      return { status: "error", message: `Failed to start voice recognition: ${error}`, data: "" };
    }
  }

  async stopVoiceRecognition(): Promise<Response> {
    try {
      const response: Response = await invoke("stopVoiceRecognition");
      if (response.status === "success") {
        this.isListening$$.next(false);
      }
      return response;
    } catch (error) {
      console.error("Error stopping voice recognition:", error);
      return { status: "error", message: `Failed to stop voice recognition: ${error}`, data: "" };
    }
  }

  async setVoiceLanguage(language: "English" | "Russian"): Promise<Response> {
    // Language is set automatically when settings are saved
    return { status: "success", message: "Language set via settings", data: "" };
  }

  private async invokeSpeak(text: string): Promise<void> {
    try {
      await invoke("speakText", { text });
    } catch (error) {
      console.error("Error speaking text:", error);
    }
  }
}
