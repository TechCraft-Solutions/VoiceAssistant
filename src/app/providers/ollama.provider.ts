import { Observable, throwError } from "rxjs";
import { BaseProvider } from "./base-provider";
import { ProviderConfig, AIOptions, ProviderCapability } from "./types";
import { createStreamingObservable } from "../services/core/streaming.service";

export class OllamaProvider extends BaseProvider {
  readonly config: ProviderConfig;
  readonly capabilities: ProviderCapability = {
    supportsStreaming: true,
    supportsVision: false,
    maxTokens: 8192,
  };

  constructor(config: ProviderConfig) {
    super();
    this.config = { ...config, enabled: config.enabled ?? true };
  }

  protected getDefaultEndpoint(): string {
    return "http://127.0.0.1:11434";
  }

  protected override getFallbackModel(): string {
    return "llama2";
  }

  protected override getHeaders(): Record<string, string> {
    return { "Content-Type": "application/json" };
  }

  protected override buildChatBody(prompt: string, options?: AIOptions): Record<string, any> {
    const model = this.getDefaultModel(options);
    return {
      model,
      messages: [{ role: "user", content: prompt }],
      stream: false,
    };
  }

  protected override getChatEndpoint(): string {
    return "/api/chat";
  }

  protected override getResponseContentPath(): string {
    return "message.content";
  }

  protected override getStreamingContentPath(): string {
    return "message.content";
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
      return throwError(() => new Error("Ollama provider not properly configured"));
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
      dataPrefix: "",
    });
  }

  async listModels(): Promise<string[]> {
    try {
      const endpoint = `${this.getEndpoint()}/api/tags`;
      const response = await fetch(endpoint, {
        method: "GET",
        headers: this.getHeaders(),
      });

      if (!response.ok) {
        return [];
      }

      const data = await response.json();
      return data.models?.map((m: any) => m.name) || [];
    } catch {
      return [];
    }
  }

  override validateConfig(): boolean {
    return !!this.config.endpoint && this.config.models.length > 0;
  }
}
