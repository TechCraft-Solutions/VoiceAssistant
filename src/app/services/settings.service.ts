/* sys lib */
import { Injectable } from "@angular/core";
import { invoke } from "@tauri-apps/api/core";

/* services */
import { BaseService } from "@services/base.service";

/* models */
import { Response } from "@models/response.model";
import { SettingsData } from "@models/setting.model";
import { listen } from "@tauri-apps/api/event";

@Injectable({
  providedIn: "root",
})
export class SettingsService extends BaseService {
  constructor() {
    super();
  }

  private windowStateListeners: Array<() => void> = [];
  private settingsSubscription: (() => void) | null = null;

  public characterWindowEnabled: boolean = false;
  public debugWindowEnabled: boolean = false;

  private stateChangeCallbacks: Array<(key: string, value: boolean) => void> = [];
  private settingsChangeCallbacks: Array<(settings: any) => void> = [];

  async loadSettings(): Promise<SettingsData> {
    try {
      const response: Response<SettingsData> = await invoke("loadSettings");
      if (response.status === "success") {
        return response.data;
      } else {
        throw new Error(response.message);
      }
    } catch (error) {
      console.error("Error loading settings:", error);
      throw error;
    }
  }

  async saveSettings(settings: SettingsData): Promise<Response<void>> {
    try {
      const response: Response<void> = await invoke("saveSettings", { settings });
      if (response.status === "success") {
        return response;
      } else {
        throw new Error(response.message);
      }
    } catch (error) {
      console.error("Error invoking save settings:", error);
      throw error;
    }
  }

  async getOllamaAvailableModels(): Promise<string[]> {
    try {
      const models: string[] = await invoke("getOllamaAvailableModels");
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

  async openFolderDialog(defaultPath?: string): Promise<string | null> {
    try {
      const selected: string | null = await invoke("openFolderDialog", { defaultPath });
      return selected;
    } catch (error) {
      console.error("Error opening folder dialog:", error);
      throw error;
    }
  }

  async openFileDialog(defaultPath?: string): Promise<string | null> {
    try {
      const selected: string | null = await invoke("openFileDialog", { defaultPath });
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
        this.debugWindowEnabled = settings.debugWindowEnabled || false;
        this.characterWindowEnabled = settings.characterWindowEnabled || false;

        this.settingsChangeCallbacks.forEach((callback) => callback(settings));
      }
    });

    const characterWindowUnlisten = await listen("character-window-state-changed", (event: any) => {
      const state = event.payload;
      if (typeof state === "boolean") {
        this.characterWindowEnabled = state;

        this.stateChangeCallbacks.forEach((callback) => callback("characterWindowEnabled", state));
      }
    });

    const debugWindowUnlisten = await listen("debug-window-state-changed", (event: any) => {
      const state = event.payload;
      if (typeof state === "boolean") {
        this.debugWindowEnabled = state;

        this.stateChangeCallbacks.forEach((callback) => callback("debugWindowEnabled", state));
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
