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
      console.error("Error loading windows:", error);
      throw error;
    }
  }

  async loadSettings(): Promise<any> {
    try {
      const response: any = await invoke("load_settings");
      if (response.status === "success") {
        return response.data;
      }
      throw new Error(response.message || "Failed to load settings");
    } catch (error) {
      console.error("Error loading settings:", error);
      throw error;
    }
  }

  async saveSettings(settings: any): Promise<Response<void>> {
    try {
      const response: Response = await invoke("save_settings", { settings });
      return response;
    } catch (error) {
      console.error("Error saving settings:", error);
      throw error;
    }
  }
}
