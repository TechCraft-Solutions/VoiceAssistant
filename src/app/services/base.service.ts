import { Injectable, inject } from "@angular/core";
import { Response } from "@models/generated/response.model";
import { LoggingService } from "./logging.service";

@Injectable({ providedIn: "root" })
export abstract class BaseService {
  protected logger = inject(LoggingService);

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
      "BaseService",
      error
    );
    return this.createErrorResponse<T>(
      `${context}: ${error instanceof Error ? error.message : String(error)}`,
      defaultData
    );
  }
}
