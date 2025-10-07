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
    const response: Response = await invoke("loadSettings");
    if (response.status === "success") {
      if (typeof response.data === "object" && response.data !== null) {
        return response.data as SettingsData;
      } else {
        throw new Error("Invalid data format received from backend");
      }
    } else {
      throw new Error(response.message);
    }
  }

  async saveSettings(settings: SettingsData): Promise<Response> {
    try {
      const response: Response = await invoke("saveSettings", { settings });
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
}
