/* sys lib */
import { Injectable, inject } from "@angular/core";
import { invoke } from "@tauri-apps/api/core";
import { listen, Event } from "@tauri-apps/api/event";
import { LoggingService } from "@services/logging.service";
import { getLoggingService } from "@tauri-apps/logger";

@Injectable({
  providedIn: "root",
})
export class DebugService {
  private logger = getLoggingService();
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
