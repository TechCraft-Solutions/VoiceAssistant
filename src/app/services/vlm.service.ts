import { Injectable } from "@angular/core";
import { getAppLogger } from "@services/logging.service";
import {
  ProviderRegistry,
  AIOptions,
  providerRegistry,
} from "@features/ai/providers/registry.service";
import { UnifiedStorageService } from "@core/services/unified-storage.service";
import { TauriApiService } from "@app/api/tauri-api.service";
import { WindowInfo } from "@models/app-selector.model";
import { Response } from "@models/generated/response.model";

@Injectable({ providedIn: "root" })
export class VlmService {
  private logger = getAppLogger();

  constructor(
    private unifiedStorage: UnifiedStorageService,
    private tauriApi: TauriApiService
  ) {
    this.logger.debug("VlmService: Initialized", { context: "VlmService" });
  }

  async processFrame(imageData: string, prompt: string, options?: AIOptions): Promise<string> {
    const providerId = this.unifiedStorage.settings()?.selected_vlm;

    if (!providerId) {
      this.logger.error("No VLM provider selected", undefined, { context: "VlmService" });
      throw new Error("No VLM provider selected");
    }

    const provider = providerRegistry.get(providerId);
    if (!provider) {
      this.logger.error(`VLM provider ${providerId} not found`, undefined, {
        context: "VlmService",
      });
      throw new Error(`VLM provider ${providerId} not found`);
    }

    if ("processFrame" in provider && typeof provider.processFrame === "function") {
      return (provider as any).processFrame(imageData, prompt, options);
    }

    const enhancedPrompt = `[Image analysis] ${prompt}\n\nImage data: ${imageData.substring(0, 100)}...`;
    if (!provider.complete) {
      throw new Error(`Provider ${providerId} does not support text completion`);
    }
    return provider.complete(enhancedPrompt, options);
  }

  async listWindows(): Promise<{ status: string; data: WindowInfo[]; message?: string }> {
    try {
      const response =
        await this.tauriApi.invoke<
          Response<Array<{ id: number; title: string; app_name: string }>>
        >("list_windows");
      const windows: WindowInfo[] = (response.data ?? []).map((w) => ({
        id: w.id,
        pid: null,
        title: w.title,
        app_name: w.app_name,
        is_enabled: true,
      }));
      return { status: "success", data: windows };
    } catch (error) {
      this.logger.error("List windows failed", error, { context: "VlmService" });
      return { status: "error", data: [], message: String(error) };
    }
  }

  async testConnection(): Promise<boolean> {
    const providerId = this.unifiedStorage.settings()?.selected_vlm;
    if (!providerId) return false;
    return providerRegistry.testProvider(providerId);
  }

  async startVlmRecognition(windowId: number | null, mode: string): Promise<void> {
    try {
      this.logger.debug("Starting VLM recognition", { context: "VlmService", windowId, mode });
      await this.tauriApi.invoke("start_vlm_recognition", { windowId, mode });
    } catch (error) {
      this.logger.error("Start VLM recognition failed", error, { context: "VlmService" });
      throw error;
    }
  }

  async stopVlmRecognition(): Promise<void> {
    try {
      this.logger.debug("Stopping VLM recognition", { context: "VlmService" });
      await this.tauriApi.invoke("stop_vlm_recognition");
    } catch (error) {
      this.logger.error("Stop VLM recognition failed", error, { context: "VlmService" });
      throw error;
    }
  }

  getCurrentProviderId(): string | null {
    return this.unifiedStorage.settings()?.selected_vlm ?? null;
  }
}
