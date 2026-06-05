/* sys lib */
import { Injectable } from "@angular/core";
import { invoke } from "@tauri-apps/api/core";

/* services */
import { BaseService } from "@services/base.service";
import { UnifiedStorageService } from "./core/unified-storage.service";

/* models */
import { Response } from "@models/generated/response.model";
import { SettingsModel } from "@models/generated/settings.model";
import { listen } from "@tauri-apps/api/event";

@Injectable({
  providedIn: "root",
})
export class SettingsService extends BaseService {
  constructor(private unifiedStorage: UnifiedStorageService) {
    super();
  }

  private windowStateListeners: Array<() => void> = [];
  private settingsSubscription: (() => void) | null = null;

  public characterWindowEnabled: boolean = false;
  public debugWindowEnabled: boolean = false;

  private stateChangeCallbacks: Array<(key: string, value: boolean) => void> = [];
  private settingsChangeCallbacks: Array<(settings: any) => void> = [];

  async loadSettings(): Promise<SettingsModel> {
    try {
      const settings = await this.unifiedStorage.loadSettings();
      if (!settings) {
        throw new Error("Failed to load settings");
      }
      return settings;
    } catch (error) {
      console.error("Error loading settings:", error);
      throw error;
    }
  }

  async saveSettings(settings: SettingsModel): Promise<Response<void>> {
    try {
      await this.unifiedStorage.saveSettings(settings);
      return { status: "success", message: "Settings saved", data: undefined };
    } catch (error) {
      console.error("Error saving settings:", error);
      throw error;
    }
  }

  async getOllamaAvailableModels(): Promise<string[]> {
    try {
      const models: string[] = await invoke("get_ollama_available_models");
      return models;
    } catch (error) {
      console.error("Error fetching Ollama models:", error);
      throw error;
    }
  }

  async getTauriSttInputDevices(): Promise<string[]> {
    try {
      const devices: string[] = await invoke("get_input_devices");
      return devices;
    } catch (error) {
      console.error("Error fetching Tauri STT input devices:", error);
      throw error;
    }
  }

  async getVoskModelStatus(): Promise<{ english: string; russian: string }> {
    try {
      const status: { english: string; russian: string } = await invoke("get_vosk_model_status");
      return status;
    } catch (error) {
      console.error("Error fetching Vosk model status:", error);
      throw error;
    }
  }

  async downloadVoskModel(
    language: string,
    targetPath: string,
    onProgress?: (progress: number) => void
  ): Promise<void> {
    try {
      await invoke("download_vosk_model", { language, targetPath });
    } catch (error) {
      console.error("Error downloading Vosk model:", error);
      throw error;
    }
  }

  async validateModelPath(language: string, path: string): Promise<boolean> {
    try {
      const isValid: boolean = await invoke("validate_model_path", { language, path });
      return isValid;
    } catch (error) {
      console.error("Error validating model path:", error);
      return false;
    }
  }

  async listDirectory(path: string, filterExtension?: string): Promise<string[]> {
    try {
      const response = await invoke<Response<string[]>>("list_directory", {
        path,
        filterExtension,
      });
      if (response.status === "success" && response.data) {
        return response.data;
      }
      console.error("Error listing directory:", response.message);
      return [];
    } catch (error) {
      console.error("Error listing directory:", error);
      return [];
    }
  }

  async getDefaultSttModelPath(): Promise<string> {
    try {
      const response = await invoke<Response<string>>("get_default_stt_model_path");
      if (response.status === "success" && response.data) {
        return response.data;
      }
      console.error("Error getting default STT path:", response.message);
      return "";
    } catch (error) {
      console.error("Error getting default STT path:", error);
      return "";
    }
  }

  async getDefaultTtsModelPath(): Promise<string> {
    try {
      const response = await invoke<Response<string>>("get_default_tts_model_path");
      if (response.status === "success" && response.data) {
        return response.data;
      }
      console.error("Error getting default TTS path:", response.message);
      return "";
    } catch (error) {
      console.error("Error getting default TTS path:", error);
      return "";
    }
  }

  async openFolderDialog(defaultPath?: string): Promise<string | null> {
    try {
      const selected: string | null = await invoke("open_folder_dialog", { defaultPath });
      return selected;
    } catch (error) {
      console.error("Error opening folder dialog:", error);
      throw error;
    }
  }

  async openFileDialog(defaultPath?: string): Promise<string | null> {
    try {
      const selected: string | null = await invoke("open_file_dialog", { defaultPath });
      return selected;
    } catch (error) {
      console.error("Error opening file dialog:", error);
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

  addSettingsChangeListener(callback: (settings: any) => void) {
    this.settingsChangeCallbacks.push(callback);
  }

  removeSettingsChangeListener(callback: (settings: any) => void) {
    const index = this.settingsChangeCallbacks.indexOf(callback);
    if (index > -1) {
      this.settingsChangeCallbacks.splice(index, 1);
    }
  }

  async listenersWindows() {
    this.settingsSubscription = await listen("settings-changed", (event: any) => {
      const settings = event.payload;
      if (settings && typeof settings === "object") {
        this.debugWindowEnabled = settings.debug_window_enabled || false;
        this.characterWindowEnabled = settings.character_window_enabled || false;

        this.settingsChangeCallbacks.forEach((callback) => callback(settings));
      }
    });

    const characterWindowUnlisten = await listen("character-window-state-changed", (event: any) => {
      const state = event.payload;
      if (typeof state === "boolean") {
        this.characterWindowEnabled = state;

        this.stateChangeCallbacks.forEach((callback) =>
          callback("character_window_enabled", state)
        );
      }
    });

    const debugWindowUnlisten = await listen("debug-window-state-changed", (event: any) => {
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
