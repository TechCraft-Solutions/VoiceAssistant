import { Injectable } from "@angular/core";
import { ProviderRegistry } from "../../providers/registry.service";
import { UnifiedStorageService } from "../core/unified-storage.service";
import { invoke } from "@tauri-apps/api/core";
import { AIOptions } from "../../providers/types";
import { WindowInfo } from "../../models/app-selector.model";
import { Response } from "../../models/generated/response.model";

@Injectable({ providedIn: "root" })
export class VlmService {
  constructor(
    private providerRegistry: ProviderRegistry,
    private unifiedStorage: UnifiedStorageService
  ) {}

  async processFrame(imageData: string, prompt: string, options?: AIOptions): Promise<string> {
    const providerId = this.unifiedStorage.settings()?.selected_vlm;

    if (!providerId) {
      throw new Error("No VLM provider selected");
    }

    const provider = this.providerRegistry.get(providerId);
    if (!provider) {
      throw new Error(`VLM provider ${providerId} not found`);
    }

    if ("processFrame" in provider && typeof provider.processFrame === "function") {
      return (provider as any).processFrame(imageData, prompt, options);
    }

    const enhancedPrompt = `[Image analysis] ${prompt}\n\nImage data: ${imageData.substring(0, 100)}...`;
    return provider.complete(enhancedPrompt, options);
  }

  async listWindows(): Promise<{ status: string; data: WindowInfo[]; message?: string }> {
    try {
      const response =
        await invoke<Response<Array<{ id: number; title: string; app_name: string }>>>(
          "list_windows"
        );
      const windows: WindowInfo[] = response.data.map((w) => ({
        id: w.id,
        pid: null,
        title: w.title,
        app_name: w.app_name,
        is_enabled: true,
      }));
      return { status: "success", data: windows };
    } catch (error) {
      console.error("[VlmService] List windows failed:", error);
      return { status: "error", data: [], message: String(error) };
    }
  }

  async testConnection(): Promise<boolean> {
    const providerId = this.unifiedStorage.settings()?.selected_vlm;
    if (!providerId) return false;
    return this.providerRegistry.testProvider(providerId);
  }

  async startVlmRecognition(windowId: number | null, mode: string): Promise<void> {
    try {
      await invoke("start_vlm_recognition", { windowId, mode });
    } catch (error) {
      console.error("[VlmService] Start VLM recognition failed:", error);
      throw error;
    }
  }

  async stopVlmRecognition(): Promise<void> {
    try {
      await invoke("stop_vlm_recognition");
    } catch (error) {
      console.error("[VlmService] Stop VLM recognition failed:", error);
      throw error;
    }
  }

  getCurrentProviderId(): string | null {
    return this.unifiedStorage.settings()?.selected_vlm ?? null;
  }
}
