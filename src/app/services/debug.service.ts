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
      await invoke("createDebugWindow");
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

  public async isDebugWindowOpen(): Promise<boolean> {
    try {
      return await invoke("isDebugWindowOpen");
    } catch (error) {
      console.error("Failed to check if debug window is open:", error);
      return false;
    }
  }

  public async startLogListening(callback: (event: Event<any>) => void): Promise<void> {
    this.stopLogListening();

    this.eventUnlisten = await listen("app-log", callback);
  }

  public stopLogListening(): void {
    if (this.eventUnlisten) {
      this.eventUnlisten();
      this.eventUnlisten = null;
    }
  }
}
