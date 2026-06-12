/* sys lib */
import { Injectable } from "@angular/core";
import { invoke } from "@tauri-apps/api/core";

/* services */
import { BaseService } from "@services/base.service";

/* models */
import { WindowInfo } from "@models/app-selector.model";
import { Response } from "@models/generated/response.model";

@Injectable({
  providedIn: "root",
})
export class WindowService extends BaseService {
  async loadWindows(): Promise<WindowInfo[]> {
    this.logger.debug("loadWindows: Loading window list", "WindowService");
    try {
      const response: any = await invoke("list_windows");
      if (response.status !== "success") {
        throw new Error(response.message || "Failed to load windows");
      }
      const windows: any[] = response.data;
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
      this.logger.error("loadWindows: Error loading windows", "WindowService", error);
      throw error;
    }
  }

  async loadSettings(): Promise<any> {
    this.logger.debug("loadSettings: Loading settings", "WindowService");
    try {
      const response: any = await invoke("load_settings");
      if (response.status === "success") {
        return response.data;
      }
      throw new Error(response.message || "Failed to load settings");
    } catch (error) {
      this.logger.error("loadSettings: Error loading settings", "WindowService", error);
      throw error;
    }
  }

  async saveSettings(settings: any): Promise<Response<void>> {
    this.logger.debug("saveSettings: Saving settings", "WindowService");
    try {
      const response: Response = await invoke("save_settings", { settings });
      return response;
    } catch (error) {
      this.logger.error("saveSettings: Error saving settings", "WindowService", error);
      throw error;
    }
  }
}
