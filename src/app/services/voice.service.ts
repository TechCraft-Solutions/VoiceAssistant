/* sys lib */
import { Injectable, signal } from "@angular/core";
import { listen } from "@tauri-apps/api/event";

/* services */
import { BaseService } from "@services/base-crud.service";
import { TauriApiService } from "@app/api/tauri-api.service";

/* models */
import { Response } from "@models/generated/response.model";
import { SettingsModel } from "@models/generated/settings.model";

@Injectable({
  providedIn: "root",
})
export class VoiceService extends BaseService {
  private readonly _isListening = signal(false);
  readonly isListening = this._isListening.asReadonly();

  constructor(private tauriApi: TauriApiService) {
    super();
    this.logger.debug("VoiceService: Initialized", { context: "VoiceService" });
    this.setupListener();
  }

  private async setupListener() {
    await listen<{ isListening: boolean }>("VoskStateChanged", (event) => {
      this._isListening.set(event.payload.isListening);
    });
  }

  private async invokeVoiceRecognition(invokeArgs?: {
    listenToAppAudio: boolean;
  }): Promise<Response> {
    try {
      const response: Response = await this.tauriApi.invoke("start_voice_recognition", invokeArgs);
      if (response.status === "success") {
        this._isListening.set(true);
      }
      return response;
    } catch (error) {
      this.logger.error("Failed to start voice recognition", error, { context: "VoiceService" });
      return this.handleError<string>(error, "", "Failed to start voice recognition");
    }
  }

  async startVoiceRecognition(listenToAppAudio: boolean): Promise<Response> {
    return this.invokeVoiceRecognition({ listenToAppAudio });
  }

  async startApplicationOnlyRecognition(): Promise<Response> {
    try {
      const response: Response = await this.tauriApi.invoke("start_application_only_recognition");
      if (response.status === "success") {
        this._isListening.set(true);
      }
      return response;
    } catch (error) {
      this.logger.error("Failed to start application-only voice recognition", error, {
        context: "VoiceService",
      });
      return this.handleError<string>(
        error,
        "",
        "Failed to start application-only voice recognition"
      );
    }
  }

  async stopVoiceRecognition(): Promise<Response> {
    try {
      const response: Response = await this.tauriApi.invoke("stop_voice_recognition");
      if (response.status === "success") {
        this._isListening.set(false);
      }
      return response;
    } catch (error) {
      this.logger.error("Failed to stop voice recognition", error, { context: "VoiceService" });
      return this.handleError<string>(error, "", "Failed to stop voice recognition");
    }
  }

  async loadSettings(): Promise<SettingsModel> {
    try {
      const response: { status: string; message?: string; data: SettingsModel } =
        await this.tauriApi.invoke("load_settings");
      if (response.status === "success") {
        return response.data;
      }
      throw new Error(response.message || "Failed to load settings");
    } catch (error) {
      this.logger.error("Failed to load settings", error, { context: "VoiceService" });
      throw error;
    }
  }

  async saveSettings(settings: SettingsModel): Promise<Response> {
    try {
      const response: Response = await this.tauriApi.invoke("save_settings", { settings });
      return response;
    } catch (error) {
      this.logger.error("Failed to save settings", error, { context: "VoiceService" });
      throw error;
    }
  }
}
