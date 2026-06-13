import { Injectable, signal, computed, inject } from "@angular/core";
import { v4 as uuidv4 } from "uuid";
import { environment } from "../../environments/environment";
import { MAX_LOG_ENTRIES } from "../utils/constants";
import { TauriApiService } from "@app/api/tauri-api.service";

export type LogLevel = "debug" | "info" | "warn" | "error" | "success" | "off";
export type LogCategory = "api" | "service" | "component" | "system" | "rust";

export interface LogEntry {
  id: string;
  level: LogLevel;
  category: LogCategory;
  message: string;
  context: string;
  timestamp: Date;
  duration?: number;
  operationId?: string;
  parentOperationId?: string;
  data?: unknown;
  stackTrace?: string;
  error?: {
    name: string;
    message: string;
    stack?: string;
  };
}

export interface OperationLog {
  id: string;
  name: string;
  category: LogCategory;
  startTime: Date;
  endTime?: Date;
  duration?: number;
  status: "pending" | "success" | "error";
  input?: unknown;
  output?: unknown;
  error?: string;
}

@Injectable({ providedIn: "root" })
export class LoggingService {
  private tauriApi = inject(TauriApiService);

  private readonly _levels = signal<Record<LogLevel, boolean>>({
    debug: environment.logging.levels.debug,
    info: environment.logging.levels.info,
    warn: environment.logging.levels.warn,
    error: environment.logging.levels.error,
    success: environment.logging.levels.success,
    off: false,
  });
  private readonly _consoleOutput = signal(environment.logging.consoleOutput);
  private readonly _fileOutput = signal(environment.logging.fileOutput);
  private readonly _memoryOutput = signal(true);
  private readonly _enabled = signal(environment.logging.enabled);

  private readonly _logs = signal<LogEntry[]>([]);
  private readonly _operations = signal<OperationLog[]>([]);

  readonly logs = this._logs.asReadonly();
  readonly operations = this._operations.asReadonly();

  readonly levels = this._levels.asReadonly();
  readonly consoleOutput = this._consoleOutput.asReadonly();
  readonly fileOutput = this._fileOutput.asReadonly();
  readonly enabled = this._enabled.asReadonly();

  readonly isEnabled = computed(() => this._enabled());

  readonly errorLogs = computed(() =>
    this._logs().filter((l) => l.level === "error" || l.level === "warn")
  );
  readonly apiLogs = computed(() => this._logs().filter((l) => l.category === "api"));
  readonly serviceLogs = computed(() => this._logs().filter((l) => l.category === "service"));

  private shouldLog(level: LogLevel): boolean {
    if (!this.isEnabled()) return false;
    return this._levels()[level];
  }

  debug(message: string, context?: string, data?: unknown): string {
    return this.log("debug", "system", message, context, data);
  }

  info(message: string, context?: string, data?: unknown): string {
    return this.log("info", "system", message, context, data);
  }

  warn(message: string, context?: string, data?: unknown): string {
    return this.log("warn", "system", message, context, data);
  }

  error(message: string, context?: string, data?: unknown): string {
    return this.log("error", "system", message, context, data);
  }

  success(message: string, context?: string, data?: unknown): string {
    return this.log("success", "system", message, context, data);
  }

  log(
    level: LogLevel,
    category: LogCategory,
    message: string,
    context?: string,
    data?: unknown,
    operationId?: string,
    parentOperationId?: string
  ): string {
    if (!this.shouldLog(level)) return "";

    const id = uuidv4();
    const entry: LogEntry = {
      id,
      level,
      category,
      message,
      context: context || "App",
      timestamp: new Date(),
      operationId,
      parentOperationId,
      data: this.sanitizeData(data),
    };

    this.addLog(entry);
    return id;
  }

  logApiCall(command: string, args?: Record<string, unknown>, operationId?: string): string {
    const id = operationId || uuidv4();
    this.log(
      "debug",
      "api",
      `API_CALL: ${command}`,
      "TauriApi",
      { args: this.sanitizeData(args) },
      id
    );
    return id;
  }

  logApiResponse(
    operationId: string,
    response: unknown,
    duration: number,
    status: "success" | "error",
    error?: unknown
  ): void {
    const level = status === "error" ? "error" : "debug";
    this.log(
      level,
      "api",
      `API_RESPONSE: ${status} (${duration}ms)`,
      "TauriApi",
      { response: this.sanitizeData(response), error },
      operationId
    );
  }

  logServiceEntry(
    serviceName: string,
    methodName: string,
    args?: unknown,
    parentOperationId?: string
  ): string {
    const id = uuidv4();
    this.log(
      "debug",
      "service",
      `ENTRY: ${serviceName}.${methodName}()`,
      serviceName,
      { args },
      id,
      parentOperationId
    );
    return id;
  }

  logServiceExit(operationId: string, result?: unknown, duration?: number): void {
    this.log("debug", "service", `EXIT`, "Service", { result, duration }, operationId);
  }

  logComponentAction(
    componentName: string,
    action: string,
    data?: unknown,
    parentOperationId?: string
  ): string {
    const id = uuidv4();
    this.log(
      "info",
      "component",
      `ACTION: ${action}`,
      componentName,
      { data },
      id,
      parentOperationId
    );
    return id;
  }

  logError(error: Error, context: string, operationId?: string): string {
    const id = uuidv4();
    const entry: LogEntry = {
      id,
      level: "error",
      category: "system",
      message: error.message,
      context,
      timestamp: new Date(),
      operationId,
      error: {
        name: error.name,
        message: error.message,
        stack: error.stack,
      },
      stackTrace: error.stack,
    };

    this.addLog(entry);
    return id;
  }

  startOperation(name: string, category: LogCategory, input?: unknown): OperationLog {
    const operation: OperationLog = {
      id: uuidv4(),
      name,
      category,
      startTime: new Date(),
      status: "pending",
      input: this.sanitizeData(input),
    };

    this._operations.update((ops) => [operation, ...ops].slice(0, 500));
    return operation;
  }

  completeOperation(operationId: string, output?: unknown, error?: string): void {
    this._operations.update((ops) => {
      const index = ops.findIndex((o) => o.id === operationId);
      if (index === -1) return ops;

      const op = ops[index];
      const completed: OperationLog = {
        ...op,
        endTime: new Date(),
        duration: new Date().getTime() - op.startTime.getTime(),
        status: error ? "error" : "success",
        output: this.sanitizeData(output),
        error,
      };

      const newOps = [...ops];
      newOps[index] = completed;
      return newOps;
    });
  }

  private addLog(entry: LogEntry): void {
    if (this._memoryOutput()) {
      this._logs.update((logs) => [entry, ...logs].slice(0, MAX_LOG_ENTRIES));
    }

    if (this._consoleOutput()) {
      this.outputToConsole(entry);
    }

    if (this._fileOutput()) {
      this.outputToFile(entry);
    }
  }

  private outputToConsole(entry: LogEntry): void {
    const prefix = `[${entry.category.toUpperCase()}] [${entry.context}]`;
    const extras = entry.duration ? ` [${entry.duration}ms]` : "";
    const fullPrefix = `${prefix}${extras}`;

    switch (entry.level) {
      case "debug":
        console.debug(`${fullPrefix} ${entry.message}`, entry.data ?? "");
        break;
      case "info":
        console.info(`${fullPrefix} ${entry.message}`, entry.data ?? "");
        break;
      case "success":
        console.log(`${fullPrefix} ✓ ${entry.message}`, entry.data ?? "");
        break;
      case "warn":
        console.warn(`${fullPrefix} ⚠ ${entry.message}`, entry.data ?? "");
        break;
      case "error":
        console.error(
          `${fullPrefix} ✗ ${entry.message}`,
          entry.error ?? "",
          entry.stackTrace ?? ""
        );
        break;
    }
  }

  private outputToFile(entry: LogEntry): void {
    this.tauriApi
      .invoke("write_log_file", {
        level: entry.level,
        category: entry.category,
        message: `[${entry.context}] ${entry.message}`,
        data: entry.data ? JSON.stringify(entry.data) : null,
        operationId: entry.operationId,
        timestamp: entry.timestamp.toISOString(),
      })
      .catch(() => {});
  }

  private sanitizeData(data: unknown): unknown {
    if (!data) return data;
    if (typeof data !== "object") return data;

    const sanitized: Record<string, unknown> = {};
    const redactKeys = ["password", "apiKey", "api_key", "token", "secret", "key"];

    try {
      const obj = data as Record<string, unknown>;
      for (const key of Object.keys(obj)) {
        if (redactKeys.some((k) => key.toLowerCase().includes(k))) {
          sanitized[key] = "[REDACTED]";
        } else {
          sanitized[key] = this.sanitizeData(obj[key]);
        }
      }
    } catch {
      return "[Unserializable data]";
    }

    return sanitized;
  }

  setLevel(level: LogLevel, enabled: boolean): void {
    this._levels.update((levels) => ({ ...levels, [level]: enabled }));
  }

  setConsoleOutput(enabled: boolean): void {
    this._consoleOutput.set(enabled);
  }

  setFileOutput(enabled: boolean): void {
    this._fileOutput.set(enabled);
  }

  setEnabled(enabled: boolean): void {
    this._enabled.set(enabled);
  }

  clearLogs(): void {
    this._logs.set([]);
    this._operations.set([]);
  }

  getLogsForExport(format: "json" | "csv"): string {
    const logs = this._logs();
    if (format === "json") {
      return JSON.stringify(logs, null, 2);
    }

    const headers = [
      "id",
      "timestamp",
      "level",
      "category",
      "context",
      "message",
      "duration",
      "operationId",
      "data",
      "error",
    ];
    const rows = logs.map((l) =>
      [
        l.id,
        l.timestamp.toISOString(),
        l.level,
        l.category,
        l.context,
        `"${l.message.replace(/"/g, '""')}"`,
        l.duration ?? "",
        l.operationId ?? "",
        l.data ? JSON.stringify(l.data).replace(/"/g, '""') : "",
        l.error ? JSON.stringify(l.error).replace(/"/g, '""') : "",
      ].join(",")
    );

    return [headers.join(","), ...rows].join("\n");
  }

  getProblemsSummary(): {
    total: number;
    errors: number;
    warnings: number;
    byContext: Record<string, number>;
  } {
    const errors = this._logs().filter((l) => l.level === "error");
    const warnings = this._logs().filter((l) => l.level === "warn");

    const byContext: Record<string, number> = {};
    [...errors, ...warnings].forEach((log) => {
      byContext[log.context] = (byContext[log.context] || 0) + 1;
    });

    return {
      total: errors.length + warnings.length,
      errors: errors.length,
      warnings: warnings.length,
      byContext,
    };
  }

  exportLogs(filename: string, format: "json" | "csv"): void {
    const content = this.getLogsForExport(format);
    const mimeType = format === "json" ? "application/json" : "text/csv";

    const blob = new Blob([content], { type: mimeType });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = filename;
    a.click();
    URL.revokeObjectURL(url);
  }

  shareLogs(): string {
    const problems = this.getProblemsSummary();
    const recentLogs = this._logs().slice(0, 100);

    const summary = `
=== LOG SUMMARY ===
Total Problems: ${problems.total}
Errors: ${problems.errors}
Warnings: ${problems.warnings}
By Context: ${JSON.stringify(problems.byContext, null, 2)}

=== RECENT LOGS ===
${recentLogs.map((l) => `[${l.timestamp.toISOString()}] [${l.level.toUpperCase()}] [${l.context}] ${l.message}${l.error ? ` | Error: ${l.error.message}` : ""}`).join("\n")}
    `.trim();

    return summary;
  }

  copyShareText(): void {
    const text = this.shareLogs();
    navigator.clipboard.writeText(text).catch(() => {});
  }
}
