/* sys lib */
import { Injectable } from "@angular/core";
import { invoke } from "@tauri-apps/api/core";

/* models */
import { Response } from "@models/response.model";
import { SettingsData } from "@models/setting.model";

@Injectable({
  providedIn: "root",
})
export class SettingsService {
  constructor() {}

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

  async openFolderDialog(defaultPath?: string): Promise<string | null> {
    try {
      const selected: string | null = await invoke("openFolderDialog", { defaultPath });
      return selected;
    } catch (error) {
      console.error("Error opening folder dialog:", error);
      throw error;
    }
  }
}
