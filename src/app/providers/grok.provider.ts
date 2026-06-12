import { BaseProvider } from "./base-provider";
import { ProviderConfig, ProviderCapability } from "./types";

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
    this.logger.debug("GrokProvider: Initialized", "GrokProvider");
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
}
