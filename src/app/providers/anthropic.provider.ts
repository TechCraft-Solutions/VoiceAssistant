import { Observable, throwError } from "rxjs";
import { BaseProvider } from "./base-provider";
import { ProviderConfig, AIOptions, ProviderCapability } from "./types";
import { createStreamingObservable } from "../services/core/streaming.service";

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

  protected override buildChatBody(prompt: string, options?: AIOptions): Record<string, any> {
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

  async complete(prompt: string, options?: AIOptions): Promise<string> {
    return this.executeComplete(
      prompt,
      options,
      () => `${this.getEndpoint()}${this.getChatEndpoint()}`,
      (p, o) => this.buildChatBody(p, o)
    );
  }

  override stream(prompt: string, options?: AIOptions): Observable<string> {
    if (!this.validateConfig()) {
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
