import { Injectable, inject } from "@angular/core";
import { Response } from "@models/generated/response.model";
import { LoggingService } from "@services/logging.service";
import { getLoggingService } from "@tauri-apps/logger";

@Injectable({ providedIn: "root" })
export abstract class BaseService {
  protected logger = getLoggingService();

  protected createErrorResponse<T>(message: string, defaultData: T): Response<T> {
    return {
      status: "error" as const,
      message,
      data: defaultData,
    };
  }

  protected handleError<T>(error: unknown, defaultData: T, context: string): Response<T> {
    this.logger.error(
      `${context}: ${error instanceof Error ? error.message : String(error)}`,
      error,
      { context: "BaseService" }
    );
    return this.createErrorResponse<T>(
      `${context}: ${error instanceof Error ? error.message : String(error)}`,
      defaultData
    );
  }
}
