export interface AIProvider {
  id: string;
  name: string;
  complete(prompt: string, options?: AIOptions): Promise<string>;
  testProvider?(providerId: string): Promise<boolean>;
}

export interface AIOptions {
  model?: string;
  temperature?: number;
  maxTokens?: number;
}

export class ProviderRegistry {
  private providers = new Map<string, AIProvider>();

  register(provider: AIProvider): void {
    this.providers.set(provider.id, provider);
  }

  get(id: string): AIProvider | undefined {
    return this.providers.get(id);
  }

  getAll(): AIProvider[] {
    return Array.from(this.providers.values());
  }

  testProvider(id: string): boolean {
    return this.providers.has(id);
  }
}

export const providerRegistry = new ProviderRegistry();
