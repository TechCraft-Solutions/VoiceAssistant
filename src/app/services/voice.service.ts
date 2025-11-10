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
      const errorResponse = {
        status: "error" as const,
        message: `Failed to start voice recognition: ${error}`,
        data: "",
      };
      return errorResponse;
    }
  }

  async startVoiceRecognitionWithAudioMode(listenToAppAudio: boolean): Promise<Response> {
    try {
      const response: Response = await invoke("startVoiceRecognition", { listenToAppAudio });
      if (response.status === "success") {
        this.isListening$$.next(true);
      }
      return response;
    } catch (error) {
      console.error("Error starting voice recognition:", error);
      const errorResponse = {
        status: "error" as const,
        message: `Failed to start voice recognition: ${error}`,
        data: "",
      };
      return errorResponse;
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
      const errorResponse = {
        status: "error" as const,
        message: `Failed to stop voice recognition: ${error}`,
        data: "",
      };
      return errorResponse;
    }
  }

  async setVoiceLanguage(language: "English" | "Russian"): Promise<Response> {
    return { status: "success", message: "Language set via settings", data: "" };
  }
}
