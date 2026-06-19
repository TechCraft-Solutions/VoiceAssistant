const logger = {
  debug(message: string, component: string = "app"): void {
    console.debug(`[${component}]`, message);
  },
  info(message: string, component: string = "app"): void {
    console.info(`[${component}]`, message);
  },
  warn(message: string, component: string = "app"): void {
    console.warn(`[${component}]`, message);
  },
  error(message: string, component: string = "app"): void {
    console.error(`[${component}]`, message);
  },
};

export type LogLevel = "debug" | "info" | "warn" | "error";

export interface LogEntry {
  id: string;
  level: LogLevel;
  source: string;
  message: string;
  context?: Record<string, unknown>;
  timestamp: number;
  operationId?: string;
  data?: unknown;
  durationMs?: number;
  error?: unknown;
}

export interface LogFilter {
  level?: LogLevel;
  source?: string;
  search?: string;
  startTime?: number;
  endTime?: number;
}

export interface LogFileInfo {
  path: string;
  size: number;
  created: number;
}

export interface LogStats {
  total: number;
  byLevel: Record<string, number>;
  bySource: Record<string, number>;
  byContext?: Record<string, number>;
  errors: number;
  warnings: number;
}

export interface AppLogger {
  debug(message: string, context?: Record<string, unknown>): void;
  info(message: string, context?: Record<string, unknown>): void;
  warn(message: string, context?: Record<string, unknown>, data?: unknown): void;
  error(message: string, error?: unknown, context?: Record<string, unknown>): void;
  startOperation(name: string, context?: Record<string, unknown>): string;
  completeOperation(name: string, operationId: string, success?: boolean, data?: unknown): void;
  getLogs(filter?: LogFilter): LogEntry[];
  getRecentLogs(count?: number): LogEntry[];
  getLogStats(): LogStats;
  getLogsForExport(format?: "json" | "csv" | "txt"): string;
  exportLogs(filename?: string, format?: "json" | "csv" | "txt"): void;
  setConsoleOutput(enabled: boolean): void;
  setMemoryOutput(enabled: boolean): void;
  setFileOutput(enabled: boolean): void;
  clearLogs(): void;
  clearOperations(): void;
  logApiCall(operationId: string, cmd: string, args?: Record<string, unknown>): void;
  logApiResponse(
    operationId: string,
    cmd: string,
    status: number,
    durationMs: number,
    result?: unknown
  ): void;
  getProblemsSummary(): LogStats;
  shareLogs(): string;
  logs: LogEntry[];
}

class LoggingServiceWrapper implements AppLogger {
  private loggerService = logger;

  get logs(): LogEntry[] {
    return [];
  }

  debug(message: string, context?: Record<string, unknown>): void {
    this.loggerService.debug(`[DEBUG] ${message}`);
  }

  info(message: string, context?: Record<string, unknown>): void {
    this.loggerService.info(`[INFO] ${message}`);
  }

  warn(message: string, context?: Record<string, unknown>, data?: unknown): void {
    this.loggerService.warn(message);
  }

  error(message: string, error?: unknown, context?: Record<string, unknown>): void {
    this.loggerService.error(message);
  }

  startOperation(name: string, context?: Record<string, unknown>): string {
    return "";
  }

  completeOperation(name: string, operationId: string, success?: boolean, data?: unknown): void {}

  getLogs(filter?: LogFilter): LogEntry[] {
    return [];
  }

  getRecentLogs(count?: number): LogEntry[] {
    return [];
  }

  getLogStats(): LogStats {
    return { total: 0, byLevel: {}, bySource: {}, errors: 0, warnings: 0 };
  }

  getLogsForExport(format?: "json" | "csv" | "txt"): string {
    return "";
  }

  exportLogs(filename?: string, format?: "json" | "csv" | "txt"): void {}

  setConsoleOutput(enabled: boolean): void {}

  setMemoryOutput(enabled: boolean): void {}

  setFileOutput(enabled: boolean): void {}

  clearLogs(): void {}

  clearOperations(): void {}

  logApiCall(operationId: string, cmd: string, args?: Record<string, unknown>): void {
    this.loggerService.warn(`[API CALL] ${operationId}: ${cmd}`);
  }

  logApiResponse(
    operationId: string,
    cmd: string,
    status: number,
    durationMs: number,
    result?: unknown
  ): void {
    this.loggerService.warn(`[API RESPONSE] ${operationId}: ${cmd} - ${status} (${durationMs}ms)`);
  }

  getProblemsSummary(): LogStats {
    return { total: 0, byLevel: {}, bySource: {}, errors: 0, warnings: 0 };
  }

  shareLogs(): string {
    return "";
  }
}

export function getAppLogger(): AppLogger {
  return new LoggingServiceWrapper();
}
