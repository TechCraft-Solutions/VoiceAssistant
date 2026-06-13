import { BaseProvider } from "./base-provider";
import { ProviderConfig, ProviderCapability } from "./types";
import { DEFAULT_API_PORT } from "../shared/utils/constants";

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
    this.logger.debug("LMStudioProvider: Initialized", "LMStudioProvider");
  }

  protected getDefaultEndpoint(): string {
    return `http://127.0.0.1:${DEFAULT_API_PORT}/v1`;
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

  override validateConfig(): boolean {
    return !!this.config.endpoint && this.config.models.length > 0;
  }
}
