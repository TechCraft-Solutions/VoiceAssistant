import { getLoggingService } from "@tauri-apps/logger";
import type { LogEntry, LogFilter, LogFileInfo, LogLevel } from "@tauri-apps/logger";

export type { LogEntry, LogFilter, LogFileInfo, LogLevel };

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
  private logger = getLoggingService();

  get logs(): LogEntry[] {
    return this.logger.logs;
  }

  debug(message: string, context?: Record<string, unknown>): void {
    this.logger.debug(`[DEBUG] ${message}`, context);
  }

  info(message: string, context?: Record<string, unknown>): void {
    this.logger.info(`[INFO] ${message}`, context);
  }

  warn(message: string, context?: Record<string, unknown>, data?: unknown): void {
    this.logger.warn(message, context, data);
  }

  error(message: string, error?: unknown, context?: Record<string, unknown>): void {
    this.logger.error(message, error, context);
  }

  startOperation(name: string, context?: Record<string, unknown>): string {
    return this.logger.startOperation(name, context);
  }

  completeOperation(name: string, operationId: string, success?: boolean, data?: unknown): void {
    this.logger.completeOperation(name, operationId, success, data);
  }

  getLogs(filter?: LogFilter): LogEntry[] {
    return this.logger.getLogs(filter);
  }

  getRecentLogs(count?: number): LogEntry[] {
    return this.logger.getRecentLogs(count);
  }

  getLogStats(): LogStats {
    const stats = this.logger.getLogStats();
    return {
      ...stats,
      errors: stats.byLevel["error"] || 0,
      warnings: stats.byLevel["warn"] || 0,
    };
  }

  getLogsForExport(format?: "json" | "csv" | "txt"): string {
    return this.logger.getLogsForExport(format);
  }

  exportLogs(filename?: string, format?: "json" | "csv" | "txt"): void {
    this.logger.exportLogs(filename, format);
  }

  setConsoleOutput(enabled: boolean): void {
    this.logger.setConsoleOutput(enabled);
  }

  setMemoryOutput(enabled: boolean): void {
    this.logger.setMemoryOutput(enabled);
  }

  setFileOutput(enabled: boolean): void {
    this.logger.setFileOutput(enabled);
  }

  clearLogs(): void {
    this.logger.clearLogs();
  }

  clearOperations(): void {
    this.logger.clearOperations();
  }

  logApiCall(operationId: string, cmd: string, args?: Record<string, unknown>): void {
    this.logger.warn(`[API CALL] ${operationId}: ${cmd}`, { operationId, cmd, args });
  }

  logApiResponse(
    operationId: string,
    cmd: string,
    status: number,
    durationMs: number,
    result?: unknown
  ): void {
    this.logger.warn(`[API RESPONSE] ${operationId}: ${cmd} - ${status} (${durationMs}ms)`, {
      operationId,
      cmd,
      status,
      durationMs,
      result,
    });
  }

  getProblemsSummary(): LogStats {
    const stats = this.getLogStats();
    return stats;
  }

  shareLogs(): string {
    return this.logger.getLogsForExport("txt");
  }
}

export function getAppLogger(): AppLogger {
  return new LoggingServiceWrapper();
}

export { getLoggingService } from "@tauri-apps/logger";
