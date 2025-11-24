/* sys lib */
import { Injectable } from "@angular/core";
import { invoke } from "@tauri-apps/api/core";

@Injectable({
  providedIn: "root",
})
export class DebugService {
  constructor() {}

  public async openDebugWindow(): Promise<void> {
    try {
      await invoke("enableDebugWindow");
    } catch (error) {
      console.error("Failed to open debug window:", error);
      throw error;
    }
  }
}
