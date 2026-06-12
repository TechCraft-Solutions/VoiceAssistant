import { BaseProvider } from "./base-provider";
import { ProviderConfig, ProviderCapability } from "./types";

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
    this.logger.debug("DeepSeekProvider: Initialized", "DeepSeekProvider");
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
}
