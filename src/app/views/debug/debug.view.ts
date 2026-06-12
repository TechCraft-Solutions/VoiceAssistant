/* sys lib */
import {
  Component,
  OnInit,
  OnDestroy,
  ChangeDetectionStrategy,
  inject,
  signal,
  computed,
} from "@angular/core";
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
import { LoggingService, LogEntry, LogLevel } from "@services/logging.service";

/* utils */
import { MAX_LOG_ENTRIES } from "../../utils/constants";
import { SettingsService } from "@services/settings.service";
import { LogFilterService } from "@services/log-filter.service";

@Component({
  selector: "app-debug",
  standalone: true,
  imports: [CommonModule, FormsModule, MatIconModule, ScrollingModule],
  templateUrl: "./debug.view.html",
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class DebugView implements OnInit, OnDestroy {
  private debugService = inject(DebugService);
  private notificationService = inject(NotificationService);
  private router = inject(Router);
  private themeService = inject(ThemeService);
  private settingsService = inject(SettingsService);
  private logFilterService = inject(LogFilterService);
  private logger = inject(LoggingService);

  logs: LogEntry[] = [];
  filteredLogs: LogEntry[] = [];
  displayedLogs: LogEntry[] = [];

  activeTab: "all" | "problems" | "operations" = "all";
  searchQuery = "";
  categoryFilter = "all";
  selectedLog: LogEntry | null = null;
  exportMenuOpen = false;

  isMobile = false;

  private settingsChangeListener: ((settings: any) => void) | null = null;
  private windowCloseHandler: (() => Promise<void>) | null = null;

  problemSummary = computed(() => this.logger.getProblemsSummary());
  problemCount = computed(() => this.problemSummary().total);

  ngOnInit(): void {
    this.loadLogsFromService();
    this.setupLogListener();
    this.checkDeviceType().catch(() => {});
  }

  ngOnDestroy(): void {
    this.cleanup();
    if (this.settingsChangeListener) {
      this.settingsService.removeSettingsChangeListener(this.settingsChangeListener);
    }
  }

  private loadLogsFromService(): void {
    this.logs = this.logger.logs();
    this.applyFilters();
  }

  private setupLogListener(): void {
    this.debugService.startLogListening((event: any) => {
      const logEntry: LogEntry = {
        id: Math.random().toString(36).substring(2, 15),
        level: event.payload?.level || event.level || "info",
        category: event.payload?.category || "system",
        message: event.payload?.message || event.message || "",
        context: event.payload?.context || event.context || "Rust",
        timestamp: new Date(event.payload?.timestamp || event.timestamp || Date.now()),
        operationId: event.payload?.operationId,
        data: event.payload?.data,
      };

      this.addLogEntry(logEntry);
    });
  }

  private addLogEntry(logEntry: LogEntry): void {
    this.logs = [logEntry, ...this.logs].slice(0, 2000);
    this.applyFilters();
  }

  private applyFilters(): void {
    let result = this.logs;

    // Tab filter
    if (this.activeTab === "problems") {
      result = result.filter((l) => l.level === "error" || l.level === "warn");
    }

    // Category filter
    if (this.categoryFilter !== "all") {
      result = result.filter((l) => l.category === this.categoryFilter);
    }

    // Level filter
    result = result.filter((l) => this.isLogVisible(l.level));

    // Search filter
    if (this.searchQuery) {
      const query = this.searchQuery.toLowerCase();
      result = result.filter(
        (l) =>
          l.message.toLowerCase().includes(query) ||
          l.context.toLowerCase().includes(query) ||
          l.category.toLowerCase().includes(query)
      );
    }

    this.filteredLogs = result;
  }

  onSearchChange(): void {
    this.applyFilters();
  }

  onFilterChange(): void {
    this.applyFilters();
  }

  hasProblemContext(): boolean {
    const summary = this.problemSummary();
    return !!(summary.byContext && Object.keys(summary.byContext).length > 0);
  }

  private isLogVisible(level: string): boolean {
    return this.logFilterService.isLogVisible(level);
  }

  getLogVisibility(): Record<string, boolean> {
    return this.logFilterService.getFilters();
  }

  toggleFilter(level: string): void {
    this.logFilterService.toggleFilter(level);
    this.applyFilters();
  }

  toggleExportMenu(): void {
    this.exportMenuOpen = !this.exportMenuOpen;
  }

  onClearLogs(): void {
    this.logs = [];
    this.filteredLogs = [];
    this.displayedLogs = [];
    this.logger.clearLogs();
  }

  copyLogs(): void {
    const logText = this.filteredLogs
      .map(
        (log) =>
          `[${log.timestamp.toISOString()}] [${log.level.toUpperCase()}] [${log.category}] [${log.context}] ${log.message}${log.data ? " | " + JSON.stringify(log.data) : ""}`
      )
      .join("\n");

    navigator.clipboard
      .writeText(logText)
      .then(() => {
        this.notificationService.show({ message: "Logs copied to clipboard.", status: "success" });
      })
      .catch(() => {
        this.notificationService.show({ message: "Error copying logs.", status: "error" });
      });
  }

  copyLogMessage(log: LogEntry): void {
    const text = `[${log.timestamp.toISOString()}] [${log.level.toUpperCase()}] [${log.context}] ${log.message}`;
    navigator.clipboard
      .writeText(text)
      .then(() => {
        this.notificationService.show({ message: "Log copied.", status: "success" });
      })
      .catch(() => {});
  }

  selectLog(log: LogEntry): void {
    this.selectedLog = log;
  }

  copyLogDetails(): void {
    if (!this.selectedLog) return;

    const details = {
      id: this.selectedLog.id,
      timestamp: this.selectedLog.timestamp.toISOString(),
      level: this.selectedLog.level,
      category: this.selectedLog.category,
      context: this.selectedLog.context,
      message: this.selectedLog.message,
      duration: this.selectedLog.duration,
      operationId: this.selectedLog.operationId,
      data: this.selectedLog.data,
      error: this.selectedLog.error,
      stackTrace: this.selectedLog.stackTrace,
    };

    navigator.clipboard
      .writeText(JSON.stringify(details, null, 2))
      .then(() => {
        this.notificationService.show({ message: "Log details copied.", status: "success" });
      })
      .catch(() => {});
  }

  exportLogs(format: "json" | "csv"): void {
    const filename = `logs_${new Date().toISOString().split("T")[0]}.${format}`;
    this.logger.exportLogs(filename, format);
    this.exportMenuOpen = false;
    this.notificationService.show({
      message: `Logs exported as ${format.toUpperCase()}`,
      status: "success",
    });
  }

  shareLogs(): void {
    const summary = this.logger.shareLogs();
    navigator.clipboard
      .writeText(summary)
      .then(() => {
        this.notificationService.show({
          message: "Log summary copied to clipboard.",
          status: "success",
        });
      })
      .catch(() => {
        this.notificationService.show({ message: "Failed to copy summary.", status: "error" });
      });
  }

  getLevelClass(level: string): string {
    const classes: Record<string, string> = {
      debug: "bg-gray-200 text-gray-600 dark:bg-gray-700 dark:text-gray-300",
      info: "bg-blue-100 text-blue-700 dark:bg-blue-900/50 dark:text-blue-300",
      success: "bg-green-100 text-green-700 dark:bg-green-900/50 dark:text-green-300",
      warn: "bg-yellow-100 text-yellow-700 dark:bg-yellow-900/50 dark:text-yellow-300",
      error: "bg-red-100 text-red-700 dark:bg-red-900/50 dark:text-red-300",
    };
    return classes[level] || classes["info"];
  }

  trackByLogId(index: number, log: LogEntry): string {
    return log.id;
  }

  onBack(): void {
    this.router.navigate(["/"]);
  }

  private async checkDeviceType(): Promise<void> {
    try {
      const deviceType = await invoke("get_device_type");
      this.isMobile = deviceType === "mobile";
    } catch {
      this.isMobile = false;
    }
  }

  private cleanup(): void {
    this.debugService.stopLogListening();
  }
}
