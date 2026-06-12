import { Injectable, inject } from "@angular/core";
import { BaseProvider } from "./base-provider";
import { ProviderConfig, ProviderType } from "./types";
import { OpenAIProvider } from "./openai.provider";
import { GeminiProvider } from "./gemini.provider";
import { AnthropicProvider } from "./anthropic.provider";
import { GrokProvider } from "./grok.provider";
import { DeepSeekProvider } from "./deepseek.provider";
import { QwenProvider } from "./qwen.provider";
import { OllamaProvider } from "./ollama.provider";
import { LMStudioProvider } from "./lmstudio.provider";
import { JsonDbService } from "../services/core/json-db.service";
import { LoggingService } from "@services/logging.service";

export interface ProviderModule {
  id: string;
  name: string;
  type: ProviderType;
  createProvider: (config: ProviderConfig) => BaseProvider;
}

@Injectable({ providedIn: "root" })
export class ProviderRegistry {
  private providers = new Map<string, BaseProvider>();
  private providerConfigs = new Map<string, ProviderConfig>();
  private initialized = false;
  private logger = inject(LoggingService);

  private readonly providerModules: ProviderModule[] = [
    { id: "openai", name: "OpenAI", type: "ai", createProvider: (c) => new OpenAIProvider(c) },
    {
      id: "gemini",
      name: "Google Gemini",
      type: "ai",
      createProvider: (c) => new GeminiProvider(c),
    },
    {
      id: "anthropic",
      name: "Anthropic",
      type: "ai",
      createProvider: (c) => new AnthropicProvider(c),
    },
    { id: "grok", name: "Grok", type: "ai", createProvider: (c) => new GrokProvider(c) },
    {
      id: "deepseek",
      name: "DeepSeek",
      type: "ai",
      createProvider: (c) => new DeepSeekProvider(c),
    },
    { id: "qwen", name: "Qwen", type: "ai", createProvider: (c) => new QwenProvider(c) },
    { id: "ollama", name: "Ollama", type: "ai", createProvider: (c) => new OllamaProvider(c) },
    {
      id: "lmstudio",
      name: "LM Studio",
      type: "ai",
      createProvider: (c) => new LMStudioProvider(c),
    },
  ];

  constructor(private jsonDb: JsonDbService) {
    this.logger.debug("ProviderRegistry: Initialized", "ProviderRegistry");
  }

  async initialize(): Promise<void> {
    if (this.initialized) return;

    this.logger.debug("initialize: Loading provider configs", "ProviderRegistry");
    await this.jsonDb.initialize();

    const providersConfig = await this.jsonDb.read<Record<string, ProviderConfig>>("aiProviders");

    for (const module of this.providerModules) {
      const config = providersConfig[module.id];
      if (config) {
        this.providerConfigs.set(module.id, config);
        const provider = module.createProvider(config);
        this.providers.set(module.id, provider);
      }
    }

    this.initialized = true;
    this.logger.debug("initialize: Providers initialized", "ProviderRegistry");
  }

  get(id: string): BaseProvider | undefined {
    return this.providers.get(id);
  }

  getConfig(id: string): ProviderConfig | undefined {
    return this.providerConfigs.get(id);
  }

  getAll(): BaseProvider[] {
    return Array.from(this.providers.values());
  }

  getAllConfigs(): ProviderConfig[] {
    return Array.from(this.providerConfigs.values());
  }

  getEnabled(type: ProviderType = "ai"): ProviderConfig[] {
    return this.getAllConfigs().filter((p) => p.enabled);
  }

  getProviderIds(): string[] {
    return Array.from(this.providers.keys());
  }

  getProviderInfo(): Array<{ id: string; name: string; type: ProviderType; enabled: boolean }> {
    return this.providerModules.map((m) => {
      const config = this.providerConfigs.get(m.id);
      return {
        id: m.id,
        name: m.name,
        type: m.type,
        enabled: config?.enabled ?? false,
      };
    });
  }

  async updateProviderConfig(id: string, config: Partial<ProviderConfig>): Promise<void> {
    this.logger.debug(`updateProviderConfig: Updating ${id}`, "ProviderRegistry");
    const current = this.providerConfigs.get(id);
    if (!current) return;

    const updated = { ...current, ...config };
    this.providerConfigs.set(id, updated);

    const module = this.providerModules.find((m) => m.id === id);
    if (module) {
      this.providers.set(id, module.createProvider(updated));
    }

    const providersConfig = await this.jsonDb.read<Record<string, ProviderConfig>>("aiProviders");
    providersConfig[id] = updated;
    await this.jsonDb.write("aiProviders", providersConfig);
  }

  async setEnabled(id: string, enabled: boolean): Promise<void> {
    this.logger.debug(`setEnabled: ${id} = ${enabled}`, "ProviderRegistry");
    await this.updateProviderConfig(id, { enabled });
  }

  async testProvider(id: string): Promise<boolean> {
    this.logger.debug(`testProvider: Testing ${id}`, "ProviderRegistry");
    const provider = this.providers.get(id);
    if (!provider) return false;

    try {
      return await provider.testConnection();
    } catch {
      return false;
    }
  }

  async refreshProviders(): Promise<void> {
    this.logger.debug("refreshProviders: Clearing and reinitializing", "ProviderRegistry");
    this.providers.clear();
    this.providerConfigs.clear();
    this.initialized = false;
    await this.initialize();
  }
}
