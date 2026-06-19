/* sys lib */
import { Injectable } from "@angular/core";

/* services */
import { BaseService } from "@services/base-crud.service";
import { UnifiedStorageService } from "@core/services/unified-storage.service";
import { TauriApiService } from "@app/api/tauri-api.service";

/* models */
import { Response } from "@models/generated/response.model";
import { SettingsModel } from "@models/generated/settings.model";
import { SettingsChangedPayload, WindowStatePayload } from "@models/api.models";
import { listen } from "@tauri-apps/api/event";

@Injectable({
  providedIn: "root",
})
export class SettingsService extends BaseService {
  constructor(
    private unifiedStorage: UnifiedStorageService,
    private tauriApi: TauriApiService
  ) {
    super();
    this.logger.debug("SettingsService: Initialized", { context: "SettingsService" });
  }

  private windowStateListeners: Array<() => void> = [];
  private settingsSubscription: (() => void) | null = null;

  public characterWindowEnabled: boolean = false;
  public debugWindowEnabled: boolean = false;

  private stateChangeCallbacks: Array<(key: string, value: boolean) => void> = [];
  private settingsChangeCallbacks: Array<(settings: Partial<SettingsModel>) => void> = [];

  async loadSettings(): Promise<SettingsModel> {
    try {
      const settings = await this.unifiedStorage.loadSettings();
      if (!settings) {
        throw new Error("Failed to load settings");
      }
      return settings;
    } catch (error) {
      this.logger.error("Error loading settings:", error, { context: "SettingsService" });
      throw error;
    }
  }

  async saveSettings(settings: SettingsModel): Promise<Response<void>> {
    try {
      await this.unifiedStorage.saveSettings(settings);
      return { status: "success", message: "Settings saved", data: undefined };
    } catch (error) {
      this.logger.error("Error saving settings:", error, { context: "SettingsService" });
      throw error;
    }
  }

  async getOllamaAvailableModels(): Promise<string[]> {
    try {
      const models: string[] = await this.tauriApi.invoke("get_ollama_available_models");
      return models;
    } catch (error) {
      this.logger.error("Error fetching Ollama models:", error, { context: "SettingsService" });
      throw error;
    }
  }

  async getTauriSttInputDevices(): Promise<string[]> {
    try {
      const devices: string[] = await this.tauriApi.invoke("get_input_devices");
      return devices;
    } catch (error) {
      this.logger.error("Error fetching Tauri STT input devices:", error, {
        context: "SettingsService",
      });
      throw error;
    }
  }

  async getVoskModelStatus(): Promise<{ english: string; russian: string }> {
    try {
      const status: { english: string; russian: string } =
        await this.tauriApi.invoke("get_vosk_model_status");
      return status;
    } catch (error) {
      this.logger.error("Error fetching Vosk model status:", error, { context: "SettingsService" });
      throw error;
    }
  }

  async downloadVoskModel(
    language: string,
    targetPath: string,
    onProgress?: (progress: number) => void
  ): Promise<void> {
    try {
      await this.tauriApi.invoke("download_vosk_model", { language, targetPath });
    } catch (error) {
      this.logger.error("Error downloading Vosk model:", error, { context: "SettingsService" });
      throw error;
    }
  }

  async validateModelPath(language: string, path: string): Promise<boolean> {
    try {
      const isValid: boolean = await this.tauriApi.invoke("validate_model_path", {
        language,
        path,
      });
      return isValid;
    } catch (error) {
      this.logger.error("Error validating model path:", error, { context: "SettingsService" });
      return false;
    }
  }

  async listDirectory(path: string, filterExtension?: string): Promise<string[]> {
    try {
      const response = await this.tauriApi.invoke<Response<string[]>>("list_directory", {
        path,
        filterExtension,
      });
      if (response.status === "success" && response.data) {
        return response.data;
      }
      this.logger.error("Error listing directory:", response.message, {
        context: "SettingsService",
      });
      return [];
    } catch (error) {
      this.logger.error("Error listing directory:", error, { context: "SettingsService" });
      return [];
    }
  }

  async getDefaultSttModelPath(): Promise<string> {
    try {
      const response = await this.tauriApi.invoke<Response<string>>("get_default_stt_model_path");
      if (response.status === "success" && response.data) {
        return response.data;
      }
      this.logger.error("Error getting default STT path:", response.message, {
        context: "SettingsService",
      });
      return "";
    } catch (error) {
      this.logger.error("Error getting default STT path:", error, { context: "SettingsService" });
      return "";
    }
  }

  async getDefaultTtsModelPath(): Promise<string> {
    try {
      const response = await this.tauriApi.invoke<Response<string>>("get_default_tts_model_path");
      if (response.status === "success" && response.data) {
        return response.data;
      }
      this.logger.error("Error getting default TTS path:", response.message, {
        context: "SettingsService",
      });
      return "";
    } catch (error) {
      this.logger.error("Error getting default TTS path:", error, { context: "SettingsService" });
      return "";
    }
  }

  async openFolderDialog(defaultPath?: string): Promise<string | null> {
    try {
      const selected: string | null = await this.tauriApi.invoke("open_folder_dialog", {
        defaultPath,
      });
      return selected;
    } catch (error) {
      this.logger.error("Error opening folder dialog:", error, { context: "SettingsService" });
      throw error;
    }
  }

  async openFileDialog(defaultPath?: string): Promise<string | null> {
    try {
      const selected: string | null = await this.tauriApi.invoke("open_file_dialog", {
        defaultPath,
      });
      return selected;
    } catch (error) {
      this.logger.error("Error opening file dialog:", error, { context: "SettingsService" });
      throw error;
    }
  }

  addStateChangeListener(callback: (key: string, value: boolean) => void) {
    this.stateChangeCallbacks.push(callback);
  }

  removeStateChangeListener(callback: (key: string, value: boolean) => void) {
    const index = this.stateChangeCallbacks.indexOf(callback);
    if (index > -1) {
      this.stateChangeCallbacks.splice(index, 1);
    }
  }

  addSettingsChangeListener(callback: (settings: Partial<SettingsModel>) => void) {
    this.settingsChangeCallbacks.push(callback);
  }

  removeSettingsChangeListener(callback: (settings: Partial<SettingsModel>) => void) {
    const index = this.settingsChangeCallbacks.indexOf(callback);
    if (index > -1) {
      this.settingsChangeCallbacks.splice(index, 1);
    }
  }

  async listenersWindows() {
    this.settingsSubscription = await listen<SettingsChangedPayload>(
      "settings-changed",
      (event) => {
        const settings = event.payload;
        if (settings && typeof settings === "object") {
          this.debugWindowEnabled = settings.debug_window_enabled || false;
          this.characterWindowEnabled = settings.character_window_enabled || false;

          this.settingsChangeCallbacks.forEach((callback) => callback(settings));
        }
      }
    );

    const characterWindowUnlisten = await listen<boolean>(
      "character-window-state-changed",
      (event) => {
        const state = event.payload;
        if (typeof state === "boolean") {
          this.characterWindowEnabled = state;

          this.stateChangeCallbacks.forEach((callback) =>
            callback("character_window_enabled", state)
          );
        }
      }
    );

    const debugWindowUnlisten = await listen<boolean>("debug-window-state-changed", (event) => {
      const state = event.payload;
      if (typeof state === "boolean") {
        this.debugWindowEnabled = state;

        this.stateChangeCallbacks.forEach((callback) => callback("debug_window_enabled", state));
      }
    });

    this.windowStateListeners.push(characterWindowUnlisten);
    this.windowStateListeners.push(debugWindowUnlisten);
  }

  cleanupListeners() {
    if (this.settingsSubscription) {
      this.settingsSubscription();
    }
    this.windowStateListeners.forEach((unlisten) => unlisten());
    this.windowStateListeners = [];
    this.stateChangeCallbacks = [];
    this.settingsChangeCallbacks = [];
  }
}
