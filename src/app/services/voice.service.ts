/* sys lib */
import { Injectable } from "@angular/core";
import { BehaviorSubject } from "rxjs";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

/* services */
import { BaseService } from "@services/base.service";

/* models */
import { Response } from "@models/generated/response.model";

@Injectable({
  providedIn: "root",
})
export class VoiceService extends BaseService {
  readonly isListening$$ = new BehaviorSubject<boolean>(false);
  readonly isListening$ = this.isListening$$.asObservable();

  constructor() {
    super();
    this.setupListener();
  }

  syncListeningState(): Promise<void> {
    return new Promise(async (resolve) => {
      try {
        const response = (await invoke("get_voice_recognition_state")) as Response;

        if (response.data && (response.data as any).is_listening) {
          this.isListening$$.next(true);
        }
        resolve();
      } catch (error) {
        console.error("Error syncing listening state:", error);
        resolve();
      }
    });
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
      const response: Response = await invoke("start_voice_recognition", invokeArgs);
      if (response.status === "success") {
        this.isListening$$.next(true);
      }
      return response;
    } catch (error) {
      console.error("Error starting voice recognition:", error);
      return this.handleError<string>(error, "", "Failed to start voice recognition");
    }
  }

  async startVoiceRecognition(listenToAppAudio: boolean): Promise<Response> {
    return this.invokeVoiceRecognition({ listenToAppAudio });
  }

  async startApplicationOnlyRecognition(): Promise<Response> {
    try {
      const response: Response = await invoke("start_application_only_recognition");
      if (response.status === "success") {
        this.isListening$$.next(true);
      }
      return response;
    } catch (error) {
      console.error("Error starting application-only voice recognition:", error);
      return this.handleError<string>(
        error,
        "",
        "Failed to start application-only voice recognition"
      );
    }
  }

  async stopVoiceRecognition(): Promise<Response> {
    try {
      const response: Response = await invoke("stop_voice_recognition");
      if (response.status === "success") {
        this.isListening$$.next(false);
      }
      return response;
    } catch (error) {
      console.error("Error stopping voice recognition:", error);
      return this.handleError<string>(error, "", "Failed to stop voice recognition");
    }
  }
}
