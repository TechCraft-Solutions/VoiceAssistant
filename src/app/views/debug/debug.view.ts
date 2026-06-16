/* sys lib */
import {
  Component,
  OnInit,
  OnDestroy,
  ChangeDetectionStrategy,
  inject,
  signal,
  computed,
  DestroyRef,
} from "@angular/core";
import { CommonModule } from "@angular/common";
import { FormsModule } from "@angular/forms";
import { Router } from "@angular/router";
import { ScrollingModule } from "@angular/cdk/scrolling";
import { Subject, Subscription } from "rxjs";
import { debounceTime, distinctUntilChanged } from "rxjs/operators";
import { takeUntilDestroyed, toObservable } from "@angular/core/rxjs-interop";

/* materials */
import { MatIconModule } from "@angular/material/icon";

/* services */
import { DebugService } from "@services/debug.service";
import { NotificationService } from "@services/notification.service";
import { ThemeService } from "@services/theme.service";
import { getAppLogger, LogEntry, LogLevel } from "@services/logging.service";
import { TauriApiService } from "@app/api/tauri-api.service";

/* utils */
import { MAX_LOG_ENTRIES } from "@shared/utils/constants";
import { SettingsService } from "@services/settings.service";
import { LogFilterService } from "@services/log-filter.service";

/* components */
import { ButtonComponent } from "@components/ui/button/button.component";
import { ThemeChangeEvent } from "@models/settings.model";
import { SettingsModel } from "@shared/models/settings.model";
import { Event } from "@tauri-apps/api/event";

@Component({
  selector: "app-debug",
  standalone: true,
  imports: [CommonModule, FormsModule, MatIconModule, ScrollingModule, ButtonComponent],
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
  private logger = getAppLogger();
  private tauriApi = inject(TauriApiService);
  private destroyRef = inject(DestroyRef);

  logs: LogEntry[] = [];
  filteredLogs: LogEntry[] = [];
  displayedLogs: LogEntry[] = [];

  activeTab: "all" | "problems" | "operations" = "all";
  searchQuery = "";
  categoryFilter = "all";
  selectedLog: LogEntry | null = null;
  exportMenuOpen = false;

  isMobile = false;

  private settingsChangeListener: ((settings: Partial<SettingsModel>) => void) | null = null;
  private windowCloseHandler: (() => Promise<void>) | null = null;
  private searchSignal = signal("");

  problemSummary = computed(() => this.logger.getProblemsSummary());
  problemCount = computed(() => this.problemSummary().total);

  ngOnInit(): void {
    this.loadLogsFromService();
    this.setupLogListener();
    this.setupSearchEffect();
    this.checkDeviceType().catch(() => {});
  }

  private setupSearchEffect(): void {
    toObservable(this.searchSignal)
      .pipe(debounceTime(300), distinctUntilChanged(), takeUntilDestroyed(this.destroyRef))
      .subscribe(() => {
        this.applyFilters();
      });
  }

  ngOnDestroy(): void {
    this.cleanup();
    if (this.settingsChangeListener) {
      this.settingsService.removeSettingsChangeListener(this.settingsChangeListener);
    }
  }

  private loadLogsFromService(): void {
    this.logs = this.logger.logs;
    this.applyFilters();
  }

  private setupLogListener(): void {
    this.debugService.startLogListening((event: Event<any>) => {
      const payload = event.payload as {
        level?: string;
        category?: string;
        message?: string;
        context?: string;
        timestamp?: number;
        operationId?: string;
        data?: unknown;
      };
      const logEntry: LogEntry = {
        id: Math.random().toString(36).substring(2, 15),
        level: (payload.level as LogLevel) || "info",
        source: (payload.category as string) || "system",
        message: payload.message || "",
        context:
          typeof payload.context === "string"
            ? { source: payload.context }
            : payload.context || { source: "Rust" },
        timestamp:
          typeof payload.timestamp === "number"
            ? payload.timestamp
            : new Date(payload.timestamp || Date.now()).getTime(),
        operationId: payload.operationId,
        data: payload.data,
      };

      this.addLogEntry(logEntry);
    });
  }

  private addLogEntry(logEntry: LogEntry): void {
    this.logs = [logEntry, ...this.logs].slice(0, MAX_LOG_ENTRIES);
    this.applyFilters();
  }

  private applyFilters(): void {
    let result = this.logs;

    if (this.activeTab === "problems") {
      result = result.filter((l) => l.level === "error" || l.level === "warn");
    }

    if (this.categoryFilter !== "all") {
      result = result.filter((l) => l.source === this.categoryFilter);
    }

    result = result.filter((l) => this.isLogVisible(l.level));

    if (this.searchQuery) {
      const query = this.searchQuery.toLowerCase();
      result = result.filter(
        (l) =>
          l.message.toLowerCase().includes(query) ||
          JSON.stringify(l.context).toLowerCase().includes(query) ||
          (l.source && l.source.toLowerCase().includes(query))
      );
    }

    this.filteredLogs = result;
  }

  onSearchChange(): void {
    this.searchSignal.set(this.searchQuery);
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
          `[${log.timestamp}] [${log.level.toUpperCase()}] [${log.source}] [${JSON.stringify(log.context)}] ${log.message}${log.data ? " | " + JSON.stringify(log.data) : ""}`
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
    const text = `[${log.timestamp}] [${log.level.toUpperCase()}] [${JSON.stringify(log.context)}] ${log.message}`;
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
      timestamp: this.selectedLog.timestamp,
      level: this.selectedLog.level,
      source: this.selectedLog.source,
      context: this.selectedLog.context,
      message: this.selectedLog.message,
      durationMs: this.selectedLog.durationMs,
      operationId: this.selectedLog.operationId,
      data: this.selectedLog.data,
      error: this.selectedLog.error,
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
    const summary = this.logger.getLogsForExport("txt");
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
      debug: "log-level-debug",
      info: "log-level-info",
      success: "log-level-success",
      warn: "log-level-warn",
      error: "log-level-error",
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
      const deviceType = await this.tauriApi.invoke("get_device_type");
      this.isMobile = deviceType === "mobile";
    } catch {
      this.isMobile = false;
    }
  }

  private cleanup(): void {
    this.debugService.stopLogListening();
  }
}
