import { Injectable, signal, computed, inject } from "@angular/core";
import { invoke } from "@tauri-apps/api/core";

export type LogLevel = "debug" | "info" | "warn" | "error" | "off";

export interface LogEntry {
  level: LogLevel;
  message: string;
  context: string;
  timestamp: Date;
  data?: unknown;
}

@Injectable({ providedIn: "root" })
export class LoggingService {
  private readonly _minLevel = signal<LogLevel>("info");
  private readonly _consoleOutput = signal(true);
  private readonly _fileOutput = signal(false);

  private readonly _logs = signal<LogEntry[]>([]);
  readonly logs = this._logs.asReadonly();

  readonly minLevel = this._minLevel.asReadonly();
  readonly consoleOutput = this._consoleOutput.asReadonly();
  readonly fileOutput = this._fileOutput.asReadonly();

  readonly isEnabled = computed(() => this._minLevel() !== "off");

  private readonly levelPriority: Record<LogLevel, number> = {
    debug: 0,
    info: 1,
    warn: 2,
    error: 3,
    off: 4,
  };

  private shouldLog(level: LogLevel): boolean {
    if (!this.isEnabled()) return false;
    return this.levelPriority[level] >= this.levelPriority[this._minLevel()];
  }

  debug(message: string, context?: string, data?: unknown): void {
    this.log("debug", message, context, data);
  }

  info(message: string, context?: string, data?: unknown): void {
    this.log("info", message, context, data);
  }

  warn(message: string, context?: string, data?: unknown): void {
    this.log("warn", message, context, data);
  }

  error(message: string, context?: string, data?: unknown): void {
    this.log("error", message, context, data);
  }

  private log(level: LogLevel, message: string, context?: string, data?: unknown): void {
    if (!this.shouldLog(level)) return;

    const entry: LogEntry = {
      level,
      message,
      context: context || "App",
      timestamp: new Date(),
      data,
    };

    this._logs.update((logs) => [entry, ...logs].slice(0, 1000));

    if (this._consoleOutput()) {
      const prefix = context ? `[${context}]` : "";
      switch (level) {
        case "debug":
          console.debug(`[DEBUG]${prefix} ${message}`, data ?? "");
          break;
        case "info":
          console.info(`[INFO]${prefix} ${message}`, data ?? "");
          break;
        case "warn":
          console.warn(`[WARN]${prefix} ${message}`, data ?? "");
          break;
        case "error":
          console.error(`[ERROR]${prefix} ${message}`, data ?? "");
          break;
      }
    }

    if (this._fileOutput()) {
      invoke("write_log_file", {
        level,
        message: `[${context || "App"}] ${message}`,
        data: data ? JSON.stringify(data) : null,
      }).catch(() => {});
    }
  }

  setMinLevel(level: LogLevel): void {
    this._minLevel.set(level);
  }

  setConsoleOutput(enabled: boolean): void {
    this._consoleOutput.set(enabled);
  }

  setFileOutput(enabled: boolean): void {
    this._fileOutput.set(enabled);
  }

  clearLogs(): void {
    this._logs.set([]);
  }
}
