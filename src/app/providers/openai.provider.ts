import { BaseProvider } from "./base-provider";
import { ProviderConfig, AIOptions, ProviderCapability } from "./types";

export class OpenAIProvider extends BaseProvider {
  readonly config: ProviderConfig;
  readonly capabilities: ProviderCapability = {
    supportsStreaming: true,
    supportsVision: false,
    maxTokens: 128000,
  };

  constructor(config: ProviderConfig) {
    super();
    this.config = { ...config, enabled: config.enabled ?? false };
    this.logger.debug("OpenAIProvider: Initialized", "OpenAIProvider");
  }

  protected getDefaultEndpoint(): string {
    return "https://api.openai.com/v1";
  }

  protected override getFallbackModel(): string {
    return "gpt-4";
  }
}
