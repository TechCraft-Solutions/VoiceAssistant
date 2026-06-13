import { Observable, throwError } from "rxjs";
import { BaseProvider } from "./base-provider";
import { ProviderConfig, AIOptions, ProviderCapability } from "./types";
import { createStreamingObservable } from "../services/core/streaming.service";

interface AnthropicMessage {
  role: "user" | "assistant";
  content: string;
}

export interface AnthropicBody {
  model: string;
  messages: AnthropicMessage[];
  max_tokens: number;
  temperature?: number;
}

export class AnthropicProvider extends BaseProvider {
  readonly config: ProviderConfig;
  readonly capabilities: ProviderCapability = {
    supportsStreaming: true,
    supportsVision: false,
    maxTokens: 200000,
  };

  constructor(config: ProviderConfig) {
    super();
    this.config = { ...config, enabled: config.enabled ?? false };
    this.logger.debug("AnthropicProvider: Initialized", "AnthropicProvider");
  }

  protected getDefaultEndpoint(): string {
    return "https://api.anthropic.com/v1";
  }

  protected override getFallbackModel(): string {
    return "claude-3-sonnet-20240229";
  }

  protected override getHeaders(): Record<string, string> {
    return {
      "Content-Type": "application/json",
      "x-api-key": this.config.apiKey || "",
      "anthropic-version": "2023-06-01",
    };
  }

  protected override buildChatBody(prompt: string, options?: AIOptions): AnthropicBody {
    const model = this.getDefaultModel(options);
    return {
      model,
      messages: [{ role: "user", content: prompt }],
      max_tokens: options?.maxTokens ?? 4096,
      temperature: options?.temperature ?? 0.7,
    };
  }

  protected override getChatEndpoint(): string {
    return "/messages";
  }

  protected override getResponseContentPath(): string {
    return "content[0].text";
  }

  protected override getStreamingContentPath(): string {
    return "delta.text";
  }

  override stream(prompt: string, options?: AIOptions): Observable<string> {
    this.logger.debug("stream: Starting streaming request", "AnthropicProvider");
    if (!this.validateConfig()) {
      this.logger.error("stream: Provider not properly configured", "AnthropicProvider");
      return throwError(() => new Error("Anthropic provider not properly configured"));
    }

    const endpoint = `${this.getEndpoint()}${this.getChatEndpoint()}`;
    const body = {
      ...this.buildChatBody(prompt, options),
      stream: true,
    };

    return createStreamingObservable({
      endpoint,
      headers: this.getHeaders(),
      body: JSON.stringify(body),
      contentPath: this.getStreamingContentPath(),
      doneMarker: "",
    });
  }
}
