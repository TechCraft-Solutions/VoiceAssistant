/* sys lib */
import { Injectable } from "@angular/core";

/* services */
import { BaseService } from "@services/base-crud.service";
import { TauriApiService } from "@app/api/tauri-api.service";

/* models */
import { SettingsModel } from "@models/generated/settings.model";
import { Response } from "@models/generated/response.model";
import { WindowInfo } from "@models/app-selector.model";

@Injectable({
  providedIn: "root",
})
export class WindowService extends BaseService {
  constructor(private tauriApi: TauriApiService) {
    super();
  }

  async loadWindows(): Promise<WindowInfo[]> {
    this.logger.debug("loadWindows: Loading window list", { context: "WindowService" });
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
      this.logger.error("loadWindows: Error loading windows", error, { context: "WindowService" });
      throw error;
    }
  }

  async loadSettings(): Promise<SettingsModel> {
    this.logger.debug("loadSettings: Loading settings", { context: "WindowService" });
    try {
      const response = (await this.tauriApi.invoke("load_settings")) as Response<SettingsModel>;
      if (response.status === "success") {
        return response.data!;
      }
      throw new Error(response.message || "Failed to load settings");
    } catch (error) {
      this.logger.error("loadSettings: Error loading settings", error, {
        context: "WindowService",
      });
      throw error;
    }
  }

  async saveSettings(settings: SettingsModel): Promise<Response> {
    this.logger.debug("saveSettings: Saving settings", { context: "WindowService" });
    try {
      const response = (await this.tauriApi.invoke("save_settings", { settings })) as Response;
      return response;
    } catch (error) {
      this.logger.error("saveSettings: Error saving settings", error, { context: "WindowService" });
      throw error;
    }
  }
}
