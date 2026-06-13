import { Injectable, inject } from "@angular/core";
import { invoke } from "@tauri-apps/api/core";
import { LoggingService } from "@services/logging.service";

@Injectable({ providedIn: "root" })
export class TauriApiService {
  private logger = inject(LoggingService);

  async invoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
    const operationId = this.logger.logApiCall(cmd, args);
    const startTime = Date.now();
    try {
      const result = await invoke<T>(cmd, args);
      this.logger.logApiResponse(operationId, result, Date.now() - startTime, "success");
      return result;
    } catch (error) {
      this.logger.logApiResponse(operationId, error, Date.now() - startTime, "error", error);
      throw error;
    }
  }
}
