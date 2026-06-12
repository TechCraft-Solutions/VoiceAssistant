import { BaseProvider } from "./base-provider";
import { ProviderConfig, ProviderCapability } from "./types";

export class QwenProvider extends BaseProvider {
  readonly config: ProviderConfig;
  readonly capabilities: ProviderCapability = {
    supportsStreaming: true,
    supportsVision: true,
    maxTokens: 131072,
  };

  constructor(config: ProviderConfig) {
    super();
    this.config = { ...config, enabled: config.enabled ?? false };
    this.logger.debug("QwenProvider: Initialized", "QwenProvider");
  }

  protected getDefaultEndpoint(): string {
    return "https://dashscope.aliyuncs.com/compatible-mode/v1";
  }

  protected override getFallbackModel(): string {
    return "qwen-turbo";
  }

  protected override getChatEndpoint(): string {
    return "/chat/completions";
  }
}
