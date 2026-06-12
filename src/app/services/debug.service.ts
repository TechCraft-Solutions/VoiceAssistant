/* sys lib */
import { Injectable, inject } from "@angular/core";
import { invoke } from "@tauri-apps/api/core";
import { listen, Event } from "@tauri-apps/api/event";
import { LoggingService } from "@services/logging.service";

@Injectable({
  providedIn: "root",
})
export class DebugService {
  private logger = inject(LoggingService);
  private eventUnlisten: (() => void) | null = null;

  constructor() {
    this.logger.debug("DebugService: Initialized", "DebugService");
  }

  public async startLogListening(callback: (event: Event<any>) => void): Promise<void> {
    this.logger.debug("Starting log listening", "DebugService");
    this.stopLogListening();
    this.eventUnlisten = await listen("app-log", callback);
  }

  public stopLogListening(): void {
    if (this.eventUnlisten) {
      this.logger.debug("Stopping log listening", "DebugService");
      this.eventUnlisten();
      this.eventUnlisten = null;
    }
  }
}
