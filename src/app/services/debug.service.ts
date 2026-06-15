/* sys lib */
import { Injectable } from "@angular/core";
import { getAppLogger } from "@services/logging.service";
import { invoke } from "@tauri-apps/api/core";
import { listen, Event } from "@tauri-apps/api/event";

@Injectable({
  providedIn: "root",
})
export class DebugService {
  private logger = getAppLogger();
  private eventUnlisten: (() => void) | null = null;

  constructor() {
    this.logger.debug("DebugService: Initialized", { context: "DebugService" });
  }

  public async startLogListening(callback: (event: Event<any>) => void): Promise<void> {
    this.logger.debug("Starting log listening", { context: "DebugService" });
    this.stopLogListening();
    this.eventUnlisten = await listen("app-log", callback);
  }

  public stopLogListening(): void {
    if (this.eventUnlisten) {
      this.logger.debug("Stopping log listening", { context: "DebugService" });
      this.eventUnlisten();
      this.eventUnlisten = null;
    }
  }
}
