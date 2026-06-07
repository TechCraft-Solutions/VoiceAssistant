import { BaseProvider } from "./base-provider";
import { ProviderConfig, AIOptions, ProviderCapability } from "./types";

export class GrokProvider extends BaseProvider {
  readonly config: ProviderConfig;
  readonly capabilities: ProviderCapability = {
    supportsStreaming: true,
    supportsVision: true,
    maxTokens: 131072,
  };

  constructor(config: ProviderConfig) {
    super();
    this.config = { ...config, enabled: config.enabled ?? false };
  }

  protected getDefaultEndpoint(): string {
    return "https://api.x.ai/v1";
  }

  protected override getFallbackModel(): string {
    return "grok-2";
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
}
