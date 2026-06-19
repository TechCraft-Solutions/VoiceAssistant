export interface AIOptions {
  temperature?: number;
  maxTokens?: number;
  systemPrompt?: string;
}

export interface ProviderRegistry {
  get(providerId: string): AIProvider | undefined;
  testProvider(providerId: string): Promise<boolean>;
  listProviders(): string[];
}

export interface AIProvider {
  complete?(prompt: string, options?: AIOptions): Promise<string>;
  processFrame?(imageData: string, prompt: string, options?: AIOptions): Promise<string>;
}

class ProviderRegistryImpl implements ProviderRegistry {
  private providers = new Map<string, AIProvider>();

  get(providerId: string): AIProvider | undefined {
    return this.providers.get(providerId);
  }

  async testProvider(providerId: string): Promise<boolean> {
    return this.providers.has(providerId);
  }

  listProviders(): string[] {
    return Array.from(this.providers.keys());
  }

  register(providerId: string, provider: AIProvider): void {
    this.providers.set(providerId, provider);
  }
}

export const providerRegistry = new ProviderRegistryImpl();
