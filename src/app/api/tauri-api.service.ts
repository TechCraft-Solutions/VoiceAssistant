import { Injectable, inject } from "@angular/core";
import { invoke } from "@tauri-apps/api/core";

@Injectable({ providedIn: "root" })
export class TauriApiService {
  async invoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
    const startTime = Date.now();
    try {
      const result = await invoke<T>(cmd, args);
      return result;
    } catch (error) {
      throw error;
    }
  }
}
