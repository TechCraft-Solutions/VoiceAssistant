import { Injectable } from "@angular/core";
import { getAppLogger, AppLogger } from "@services/logging.service";

@Injectable({ providedIn: "root" })
export class LoggerService {
  private readonly logger: AppLogger = getAppLogger();

  debug(message: string, context?: Record<string, unknown>): void {
    this.logger.debug(message, context);
  }

  info(message: string, context?: Record<string, unknown>): void {
    this.logger.info(message, context);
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

  getLogs() {
    return this.logger.getLogs();
  }

  getRecentLogs(count?: number) {
    return this.logger.getRecentLogs(count);
  }

  getLogStats() {
    return this.logger.getLogStats();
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
    this.logger.logApiCall(operationId, cmd, args);
  }

  logApiResponse(
    operationId: string,
    cmd: string,
    status: number,
    durationMs: number,
    result?: unknown
  ): void {
    this.logger.logApiResponse(operationId, cmd, status, durationMs, result);
  }

  getProblemsSummary() {
    return this.logger.getProblemsSummary();
  }

  shareLogs(): string {
    return this.logger.shareLogs();
  }
}
