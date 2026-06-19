/* sys lib */
import { Injectable } from "@angular/core";

/* services */
import { BaseService } from "@services/base-crud.service";
import { TauriApiService } from "@app/api/tauri-api.service";

/* entities */
import { SettingsModel } from "@entities/generated/settings.model";
import { Response } from "@entities/generated/response.model";
import { WindowInfo } from "@entities/app-selector.model";

@Injectable({
  providedIn: "root",
})
export class WindowService extends BaseService {
  constructor(private tauriApi: TauriApiService) {
    super();
  }

  async loadWindows(): Promise<WindowInfo[]> {
    try {
      const response = (await this.tauriApi.invoke("list_windows")) as Response<WindowInfo[]>;
      if (response.status !== "success") {
        throw new Error(response.message || "Failed to load windows");
      }
      const windows: WindowInfo[] = response.data ?? [];
      return windows
        .filter((window) => window.app_name && window.app_name !== "System")
        .map((window) => ({
          id: window.id,
          pid: window.pid,
          title: window.title || "Untitled",
          app_name: window.app_name,
          is_enabled: false,
        }))
        .sort((a, b) => a.app_name.localeCompare(b.app_name));
    } catch (error) {
      console.error("loadWindows: Error loading windows", error);
      throw error;
    }
  }

  async loadSettings(): Promise<SettingsModel> {
    try {
      const response = (await this.tauriApi.invoke("load_settings")) as Response<SettingsModel>;
      if (response.status === "success") {
        return response.data!;
      }
      throw new Error(response.message || "Failed to load settings");
    } catch (error) {
      console.error("loadSettings: Error loading settings", error);
      throw error;
    }
  }

  async saveSettings(settings: SettingsModel): Promise<Response> {
    try {
      const response = (await this.tauriApi.invoke("save_settings", { settings })) as Response;
      return response;
    } catch (error) {
      console.error("saveSettings: Error saving settings", error);
      throw error;
    }
  }
}
