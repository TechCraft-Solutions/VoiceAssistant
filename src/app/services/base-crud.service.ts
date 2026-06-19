import { Injectable } from "@angular/core";
import { Response } from "@entities/generated/response.model";

@Injectable({ providedIn: "root" })
export abstract class BaseService {
  protected createErrorResponse<T>(message: string, defaultData: T): Response<T> {
    return {
      status: "error" as const,
      message,
      data: defaultData,
    };
  }

  protected handleError<T>(error: unknown, defaultData: T, context: string): Response<T> {
    console.error(`${context}: ${error instanceof Error ? error.message : String(error)}`, error);
    return this.createErrorResponse<T>(
      `${context}: ${error instanceof Error ? error.message : String(error)}`,
      defaultData
    );
  }
}
