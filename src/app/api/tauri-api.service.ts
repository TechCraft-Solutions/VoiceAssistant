import { Injectable, inject } from "@angular/core";
import { invoke } from "@tauri-apps/api/core";
import { LoggingService } from "@services/logging.service";
import { getLoggingService } from "@tauri-apps/logger";

@Injectable({ providedIn: "root" })
export class TauriApiService {
  private logger = getLoggingService();

  async invoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
    const operationId = `${Date.now().toString(36)}-${Math.random().toString(36).substr(2, 9)}`;
    this.logger.logApiCall(operationId, cmd, args);
    const startTime = Date.now();
    try {
      const result = await invoke<T>(cmd, args);
      this.logger.logApiResponse(operationId, cmd, 200, Date.now() - startTime, result);
      return result;
    } catch (error) {
      this.logger.logApiResponse(operationId, cmd, 500, Date.now() - startTime, error);
      throw error;
    }
  }
}
