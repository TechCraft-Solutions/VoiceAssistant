/* sys lib */
import { Component, OnInit, OnDestroy, ChangeDetectorRef } from "@angular/core";
import { CommonModule } from "@angular/common";
import { FormsModule } from "@angular/forms";
import { Router } from "@angular/router";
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
import { SettingsListenerMixin } from "@mixins/settings-listener.mixin";
import { WindowCloseListenerMixin } from "@mixins/window-close-listener.mixin";

@Component({
  selector: "app-debug",
  standalone: true,
  imports: [CommonModule, FormsModule, MatIconModule],
  templateUrl: "./debug.view.html",
})
export class DebugView
  extends SettingsListenerMixin(WindowCloseListenerMixin(Object))
  implements OnInit, OnDestroy
{
  logs: Array<{ id: string; level: string; message: string; timestamp: Date }> = [];
  filteredLogs: Array<{ id: string; level: string; message: string; timestamp: Date }> = [];

  isMobile = false;
  currentTime: Date = new Date();
  private timeInterval: any = null;

  constructor(
    private debugService: DebugService,
    private cdr: ChangeDetectorRef,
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
    this.startTimeUpdate();
  }

  ngOnDestroy(): void {
    this.cleanup();
    this.stopTimeUpdate();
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

  private startTimeUpdate(): void {
    this.timeInterval = setInterval(() => {
      this.currentTime = new Date();
      this.cdr.detectChanges();
    }, 1000);
  }

  private stopTimeUpdate(): void {
    if (this.timeInterval) {
      clearInterval(this.timeInterval);
      this.timeInterval = null;
    }
  }

  addLogEntry(logEntry: { level: string; message: string; timestamp: string }): void {
    const newLog = {
      id: Math.random().toString(36).substring(2, 15),
      level: logEntry.level,
      message: logEntry.message,
      timestamp: new Date(logEntry.timestamp),
    };
    this.logs = [newLog, ...this.logs];

    if (this.logs.length > 1500) {
      this.logs = this.logs.slice(0, 1500);
    }

    if (this.isLogVisible(newLog.level)) {
      this.filteredLogs = [newLog, ...this.filteredLogs];

      if (this.filteredLogs.length > 1500) {
        this.filteredLogs = this.filteredLogs.slice(0, 1500);
      }
    }

    this.cdr.detectChanges();
  }

  updateLogVisibility(): void {
    this.filteredLogs = this.logs.filter((log) => this.isLogVisible(log.level));
    this.cdr.detectChanges();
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
    this.cdr.detectChanges();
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
}
