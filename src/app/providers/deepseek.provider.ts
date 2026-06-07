import { BaseProvider } from "./base-provider";
import { ProviderConfig, AIOptions, ProviderCapability } from "./types";

export class DeepSeekProvider extends BaseProvider {
  readonly config: ProviderConfig;
  readonly capabilities: ProviderCapability = {
    supportsStreaming: true,
    supportsVision: false,
    maxTokens: 163840,
  };

  constructor(config: ProviderConfig) {
    super();
    this.config = { ...config, enabled: config.enabled ?? false };
  }

  protected getDefaultEndpoint(): string {
    return "https://api.deepseek.com/v1";
  }

  protected override getFallbackModel(): string {
    return "deepseek-chat";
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
