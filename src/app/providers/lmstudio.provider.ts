import { BaseProvider } from "./base-provider";
import { ProviderConfig, AIOptions, ProviderCapability } from "./types";

export class LMStudioProvider extends BaseProvider {
  readonly config: ProviderConfig;
  readonly capabilities: ProviderCapability = {
    supportsStreaming: true,
    supportsVision: false,
    maxTokens: 4096,
  };

  constructor(config: ProviderConfig) {
    super();
    this.config = { ...config, enabled: config.enabled ?? false };
  }

  protected getDefaultEndpoint(): string {
    return "http://127.0.0.1:1234/v1";
  }

  protected override getFallbackModel(): string {
    return "local-model";
  }

  protected override getHeaders(): Record<string, string> {
    return { "Content-Type": "application/json" };
  }

  protected override getChatEndpoint(): string {
    return "/chat/completions";
  }

  async complete(prompt: string, options?: AIOptions): Promise<string> {
    return this.executeComplete(
      prompt,
      options,
      () => `${this.getEndpoint()}${this.getChatEndpoint()}`,
      (p, o) => this.buildChatBody(p, o)
    );
  }

  async listModels(): Promise<string[]> {
    try {
      const response = await fetch(`${this.getEndpoint()}/models`, {
        method: "GET",
      });

      if (!response.ok) {
        return [];
      }

      const data = await response.json();
      return data.data?.map((m: any) => m.id) || [];
    } catch {
      return [];
    }
  }

  override validateConfig(): boolean {
    return !!this.config.endpoint && this.config.models.length > 0;
  }
}
