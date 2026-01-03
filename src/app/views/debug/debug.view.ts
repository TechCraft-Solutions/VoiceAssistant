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

@Component({
  selector: "app-debug",
  standalone: true,
  imports: [CommonModule, FormsModule, MatIconModule],
  templateUrl: "./debug.view.html",
})
export class DebugView implements OnInit, OnDestroy {
  logs: Array<{ id: string; level: string; message: string; timestamp: Date }> = [];
  filteredLogs: Array<{ id: string; level: string; message: string; timestamp: Date }> = [];
  filters = {
    debug: true,
    info: true,
    warn: true,
    error: true,
    success: true,
  };

  isMobile = false;
  currentTime: Date = new Date();
  private timeInterval: any = null;
  private windowCloseListener: any = null;
  private settingsChangeListener: ((settings: any) => void) | null = null;

  constructor(
    private debugService: DebugService,
    private cdr: ChangeDetectorRef,
    private notificationService: NotificationService,
    private router: Router,
    private themeService: ThemeService,
    private settingsService: SettingsService
  ) {}

  async ngOnInit(): Promise<void> {
    await this.checkDeviceType();
    this.setupLogListener();
    this.setupWindowCloseListener();
    this.setupSettingsListener();
    this.startTimeUpdate();
  }

  ngOnDestroy(): void {
    this.cleanup();
    this.stopTimeUpdate();
    this.removeSettingsListener();
  }

  private async setupLogListener(): Promise<void> {
    this.debugService.startLogListening((event: any) => {
      const logEntry = event.payload;
      this.addLogEntry(logEntry);
    });
  }

  private async setupWindowCloseListener(): Promise<void> {
    if ((window as any).__TAURI__) {
      const { getCurrentWebviewWindow } = await import("@tauri-apps/api/webviewWindow");
      const currentWindow = getCurrentWebviewWindow();

      this.windowCloseListener = currentWindow.onCloseRequested(async () => {});
    }
  }

  private setupSettingsListener(): void {
    this.settingsChangeListener = (settings: any) => {
      if (settings && settings.currentTheme) {
        this.themeService.setTheme(settings.currentTheme);
      }
    };
    this.settingsService.addSettingsChangeListener(this.settingsChangeListener);
  }

  private cleanup(): void {
    this.debugService.stopLogListening();
    if (this.windowCloseListener) {
      this.windowCloseListener();
      this.windowCloseListener = null;
    }
  }

  private removeSettingsListener(): void {
    if (this.settingsChangeListener) {
      this.settingsService.removeSettingsChangeListener(this.settingsChangeListener);
      this.settingsChangeListener = null;
    }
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

  setIsLogVisible(level: string, isVisible: boolean): void {
    const filterLevel = level.toLowerCase();
    if (filterLevel in this.filters) {
      this.filters[filterLevel as keyof typeof this.filters] = isVisible;
    }
  }

  getLogVisibility(): Record<string, boolean> {
    return this.filters;
  }

  isLogVisible(level: string): boolean {
    const filterLevel = level.toLowerCase();
    if (filterLevel in this.filters) {
      return this.filters[filterLevel as keyof typeof this.filters];
    }
    return true;
  }

  toggleFilter(level: string): void {
    const filterLevel = level.toLowerCase();
    if (filterLevel in this.filters) {
      this.filters[filterLevel as keyof typeof this.filters] =
        !this.filters[filterLevel as keyof typeof this.filters];
    }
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
      const deviceType = await invoke("getDeviceType");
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
