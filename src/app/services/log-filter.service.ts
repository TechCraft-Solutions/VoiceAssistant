import { Injectable, inject } from "@angular/core";
import { LoggingService } from "@services/logging.service";
import { getLoggingService } from "@tauri-apps/logger";

@Injectable({ providedIn: "root" })
export class LogFilterService {
  private logger = getLoggingService();

  private filters: Record<string, boolean> = {
    error: true,
    warn: true,
    info: true,
    debug: false,
  };

  constructor() {
    this.logger.debug("LogFilterService: Initialized", { context: "LogFilterService" });
  }

  isLogVisible(level: string): boolean {
    const filterLevel = level.toLowerCase();
    return this.filters[filterLevel] ?? true;
  }

  toggleFilter(level: string): void {
    const filterLevel = level.toLowerCase();
    if (filterLevel in this.filters) {
      this.filters[filterLevel] = !this.filters[filterLevel];
      this.logger.debug("Filter toggled", {
        context: "LogFilterService",
        level: filterLevel,
        enabled: this.filters[filterLevel],
      });
    }
  }

  setFilter(level: string, enabled: boolean): void {
    this.filters[level.toLowerCase()] = enabled;
    this.logger.debug("Filter set", { context: "LogFilterService", level: level.toLowerCase(), enabled });
  }

  getFilters(): Record<string, boolean> {
    return { ...this.filters };
  }
}
