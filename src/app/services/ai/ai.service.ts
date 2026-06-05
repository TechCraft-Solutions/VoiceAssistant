import { Injectable } from "@angular/core";
import { Observable } from "rxjs";
import { ProviderRegistry } from "../../providers/registry.service";
import { UnifiedStorageService } from "../core/unified-storage.service";
import { AIOptions } from "../../providers/types";

@Injectable({ providedIn: "root" })
export class AiService {
  constructor(
    private providerRegistry: ProviderRegistry,
    private unifiedStorage: UnifiedStorageService
  ) {}

  async complete(prompt: string, options?: AIOptions): Promise<string> {
    const providerId = this.unifiedStorage.settings()?.selected_ai;

    if (!providerId) {
      throw new Error("No AI provider selected");
    }

    const provider = this.providerRegistry.get(providerId);
    if (!provider) {
      throw new Error(`Provider ${providerId} not found`);
    }

    try {
      return await provider.complete(prompt, options);
    } catch (error) {
      console.error(`[AiService] Complete failed with ${providerId}:`, error);
      throw error;
    }
  }

  async stream(prompt: string, options?: AIOptions): Promise<Observable<string>> {
    const providerId = this.unifiedStorage.settings()?.selected_ai;

    if (!providerId) {
      throw new Error("No AI provider selected");
    }

    const provider = this.providerRegistry.get(providerId);
    if (!provider) {
      throw new Error(`Provider ${providerId} not found`);
    }

    if (!provider.stream) {
      throw new Error(`Provider ${providerId} does not support streaming`);
    }

    return provider.stream(prompt, options);
  }

  async testConnection(): Promise<boolean> {
    const providerId = this.unifiedStorage.settings()?.selected_ai;
    if (!providerId) return false;
    return this.providerRegistry.testProvider(providerId);
  }

  getCurrentProviderId(): string | null {
    return this.unifiedStorage.settings()?.selected_ai ?? null;
  }

  getProviderConfig() {
    const providerId = this.getCurrentProviderId();
    if (!providerId) return null;
    return this.providerRegistry.getConfig(providerId);
  }
}
