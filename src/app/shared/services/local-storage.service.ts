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

class NoopLogger implements AppLogger {
  get logs(): LogEntry[] {
    return [];
  }
  debug(): void {}
  info(): void {}
  warn(): void {}
  error(): void {}
  startOperation(): string {
    return "";
  }
  completeOperation(): void {}
  getLogs(): LogEntry[] {
    return [];
  }
  getRecentLogs(): LogEntry[] {
    return [];
  }
  getLogStats(): LogStats {
    return { total: 0, byLevel: {}, bySource: {}, errors: 0, warnings: 0 };
  }
  getLogsForExport(): string {
    return "";
  }
  exportLogs(): void {}
  setConsoleOutput(): void {}
  setMemoryOutput(): void {}
  setFileOutput(): void {}
  clearLogs(): void {}
  clearOperations(): void {}
  logApiCall(): void {}
  logApiResponse(): void {}
  getProblemsSummary(): LogStats {
    return { total: 0, byLevel: {}, bySource: {}, errors: 0, warnings: 0 };
  }
  shareLogs(): string {
    return "";
  }
}

export function getAppLogger(): AppLogger {
  return new NoopLogger();
}
