/* sys lib */
import { Injectable } from "@angular/core";
import { invoke } from "@tauri-apps/api/core";
import { listen, Event } from "@tauri-apps/api/event";

@Injectable({
  providedIn: "root",
})
export class DebugService {
  private eventUnlisten: (() => void) | null = null;

  constructor() {}

  public async openDebugWindow(): Promise<void> {
    try {
      await invoke("enableDebugWindow");
    } catch (error) {
      console.error("Failed to open debug window:", error);
      throw error;
    }
  }

  public async closeDebugWindow(): Promise<void> {
    try {
      await invoke("closeDebugWindow");
    } catch (error) {
      console.error("Failed to close debug window:", error);
      throw error;
    }
  }

  public async startLogListening(callback: (event: Event<any>) => void): Promise<void> {
    try {
      this.eventUnlisten = await listen("app-log", callback);
    } catch (error) {
      console.error("Failed to start log listening:", error);
      throw error;
    }
  }

  public stopLogListening(): void {
    if (this.eventUnlisten) {
      this.eventUnlisten();
      this.eventUnlisten = null;
    }
  }
}
