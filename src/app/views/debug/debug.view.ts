/* sys lib */
import { Component, OnInit, OnDestroy, ChangeDetectionStrategy, inject } from "@angular/core";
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
import { LoggingService } from "@services/logging.service";

/* utils */
import { MAX_LOG_ENTRIES } from "../../utils/constants";
import { SettingsService } from "@services/settings.service";

import { LogFilterService } from "@services/log-filter.service";

type LogEntry = { id: string; level: string; message: string; timestamp: Date };

@Component({
  selector: "app-debug",
  standalone: true,
  imports: [CommonModule, FormsModule, MatIconModule, ScrollingModule],
  templateUrl: "./debug.view.html",
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class DebugView implements OnInit, OnDestroy {
  logs: LogEntry[] = [];
  filteredLogs: LogEntry[] = [];
  displayedLogs: LogEntry[] = [];

  isMobile = false;

  private settingsChangeListener: ((settings: any) => void) | null = null;
  private windowCloseHandler: (() => Promise<void>) | null = null;
  private logger = inject(LoggingService);

  constructor(
    private debugService: DebugService,
    private notificationService: NotificationService,
    private router: Router,
    private themeService: ThemeService,
    private settingsService: SettingsService,
    private logFilterService: LogFilterService
  ) {}

  async ngOnInit(): Promise<void> {
    await this.checkDeviceType();
    this.setupLogListener();
    await this.setupWindowCloseListener(() => this.cleanup());
    this.setupSettingsListener(this.settingsService, this.themeService);
  }

  ngOnDestroy(): void {
    this.cleanup();
    if (this.settingsChangeListener) {
      this.settingsService.removeSettingsChangeListener(this.settingsChangeListener);
    }
  }

  private setupSettingsListener(
    settingsService: SettingsService,
    themeService: ThemeService
  ): void {
    this.settingsChangeListener = (settings: any) => {
      if (settings && settings.current_theme) {
        themeService.setTheme(settings.current_theme);
      }
    };
    settingsService.addSettingsChangeListener(this.settingsChangeListener);
  }

  private async setupWindowCloseListener(onClose: () => Promise<void> | void): Promise<void> {
    if ((window as any).__TAURI__) {
      const { getCurrentWebviewWindow } = await import("@tauri-apps/api/webviewWindow");
      const currentWindow = getCurrentWebviewWindow();

      this.windowCloseHandler = async () => {
        await onClose();
      };

      currentWindow.onCloseRequested(async (event) => {
        event.preventDefault();
        await this.windowCloseHandler?.();
      });
    }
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
    if (this.logs.length > MAX_LOG_ENTRIES) {
      this.logs.splice(0, this.logs.length - MAX_LOG_ENTRIES);
    }

    if (this.isLogVisible(newLog.level)) {
      this.filteredLogs.push(newLog);
      if (this.filteredLogs.length > MAX_LOG_ENTRIES) {
        this.filteredLogs.splice(0, this.filteredLogs.length - MAX_LOG_ENTRIES);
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
        this.logger.error("Failed to copy logs", "DebugView", { error: err });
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
        this.logger.error("Failed to copy log message", "DebugView", { error: err });
      });
  }

  private async checkDeviceType(): Promise<void> {
    try {
      const deviceType = await invoke("get_device_type");
      this.isMobile = deviceType === "mobile";
    } catch (error) {
      this.logger.error("Failed to get device type", "DebugView", { error });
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
