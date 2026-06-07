/* sys lib */
import { Component, OnInit, OnDestroy, ChangeDetectionStrategy } from "@angular/core";
import { CommonModule } from "@angular/common";
import { FormsModule } from "@angular/forms";
import { Router } from "@angular/router";
import { ScrollingModule } from "@angular/cdk/scrolling";
import { invoke } from "@tauri-apps/api/core";

/* materials */
import { MatIconModule } from "@angular/material/icon";

/* services */
import { DebugService } from "@services/debug.service";
import { NotificationService } from "@services/notification.service";
import { ThemeService } from "@services/theme.service";
import { SettingsService } from "@services/settings.service";

import { LogFilterService } from "@services/log-filter.service";

/* mixins */
import { WindowLifecycleMixin } from "@mixins/window-lifecycle.mixin";

type LogEntry = { id: string; level: string; message: string; timestamp: Date };

@Component({
  selector: "app-debug",
  standalone: true,
  imports: [CommonModule, FormsModule, MatIconModule, ScrollingModule],
  templateUrl: "./debug.view.html",
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class DebugView extends WindowLifecycleMixin(Object) implements OnInit, OnDestroy {
  logs: LogEntry[] = [];
  filteredLogs: LogEntry[] = [];
  displayedLogs: LogEntry[] = [];

  isMobile = false;

  constructor(
    private debugService: DebugService,
    private notificationService: NotificationService,
    private router: Router,
    private themeService: ThemeService,
    private settingsService: SettingsService,
    private logFilterService: LogFilterService
  ) {
    super();
  }

  async ngOnInit(): Promise<void> {
    await this.checkDeviceType();
    this.setupLogListener();
    await this.setupWindowCloseListener(() => this.cleanup());
    this.setupSettingsListener(this.settingsService, this.themeService);
  }

  ngOnDestroy(): void {
    this.cleanup();
    this.cleanupSettingsListener(this.settingsService);
  }

  private async setupLogListener(): Promise<void> {
    this.debugService.startLogListening((event: any) => {
      const logEntry = event.payload;
      this.addLogEntry(logEntry);
    });
  }

  private cleanup(): void {
    this.debugService.stopLogListening();
  }

  addLogEntry(logEntry: { level: string; message: string; timestamp: string }): void {
    const newLog: LogEntry = {
      id: Math.random().toString(36).substring(2, 15),
      level: logEntry.level,
      message: logEntry.message,
      timestamp: new Date(logEntry.timestamp),
    };

    this.logs.push(newLog);
    if (this.logs.length > 1500) {
      this.logs.splice(0, this.logs.length - 1500);
    }

    if (this.isLogVisible(newLog.level)) {
      this.filteredLogs.push(newLog);
      if (this.filteredLogs.length > 1500) {
        this.filteredLogs.splice(0, this.filteredLogs.length - 1500);
      }
      this.updateDisplayedLogs();
    }
  }

  private updateDisplayedLogs(): void {
    this.displayedLogs = this.filteredLogs.slice().reverse();
  }

  updateLogVisibility(): void {
    this.filteredLogs = this.logs.filter((log) => this.isLogVisible(log.level));
    this.updateDisplayedLogs();
  }

  getLogVisibility(): Record<string, boolean> {
    return this.logFilterService.getFilters();
  }

  isLogVisible(level: string): boolean {
    return this.logFilterService.isLogVisible(level);
  }

  toggleFilter(level: string): void {
    this.logFilterService.toggleFilter(level);
    this.updateLogVisibility();
  }

  clearLogs(): void {
    this.logs = [];
    this.filteredLogs = [];
    this.displayedLogs = [];
  }

  copyLogs(): void {
    const logText = this.filteredLogs
      .map((log) => `[${log.timestamp.toLocaleString()}] [${log.level}] ${log.message}`)
      .join("\n");

    navigator.clipboard
      .writeText(logText)
      .then(() => {
        this.notificationService.show({ message: "Logs copied to clipboard.", status: "success" });
      })
      .catch((err) => {
        this.notificationService.show({ message: "Error copying to clipboard.", status: "error" });
        console.error("Failed to copy logs:", err);
      });
  }

  onClearLogs(): void {
    this.clearLogs();
  }

  onCopyLogs(): void {
    this.copyLogs();
  }

  copyLogMessage(message: string): void {
    navigator.clipboard
      .writeText(message)
      .then(() => {
        this.notificationService.show({ message: "Log copied to clipboard.", status: "success" });
      })
      .catch((err) => {
        this.notificationService.show({ message: "Error copying to clipboard.", status: "error" });
        console.error("Failed to copy log message:", err);
      });
  }

  private async checkDeviceType(): Promise<void> {
    try {
      const deviceType = await invoke("get_device_type");
      this.isMobile = deviceType === "mobile";
    } catch (error) {
      console.error("Failed to get device type:", error);
      this.isMobile = false;
    }
  }

  onBack(): void {
    this.router.navigate(["/"]);
  }

  trackByLogId(index: number, log: LogEntry): string {
    return log.id;
  }
}
