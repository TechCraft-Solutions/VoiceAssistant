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
    this.syncListeningState();
  }

  private async syncListeningState() {
    try {
      await new Promise((resolve) => setTimeout(resolve, 1000));

      const response = (await invoke("getVoiceRecognitionState")) as Response;

      if (response.data && (response.data as any).isListening) {
        this.isListening$$.next(true);
      }
    } catch (error) {
      console.error("Error syncing listening state:", error);
    }
  }

  private async setupListener() {
    await listen<{ isListening: boolean }>("VoskStateChanged", (event) => {
      this.isListening$$.next(event.payload.isListening);
    });
  }

  private async invokeVoiceRecognition(invokeArgs?: {
    listenToAppAudio: boolean;
  }): Promise<Response> {
    try {
      const response: Response = await invoke("startVoiceRecognition", invokeArgs);
      if (response.status === "success") {
        this.isListening$$.next(true);
      }
      return response;
    } catch (error) {
      console.error("Error starting voice recognition:", error);
      return {
        status: "error" as const,
        message: `Failed to start voice recognition: ${error}`,
        data: "",
      };
    }
  }

  async startVoiceRecognition(listenToAppAudio: boolean): Promise<Response> {
    return this.invokeVoiceRecognition({ listenToAppAudio });
  }

  async startApplicationOnlyRecognition(): Promise<Response> {
    try {
      const response: Response = await invoke("startApplicationOnlyRecognition");
      if (response.status === "success") {
        this.isListening$$.next(true);
      }
      return response;
    } catch (error) {
      console.error("Error starting application-only voice recognition:", error);
      return {
        status: "error" as const,
        message: `Failed to start application-only voice recognition: ${error}`,
        data: "",
      };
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
}
