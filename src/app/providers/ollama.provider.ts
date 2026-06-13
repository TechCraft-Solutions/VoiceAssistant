import { Observable, throwError } from "rxjs";
import { BaseProvider } from "./base-provider";
import { ProviderConfig, AIOptions, ProviderCapability } from "./types";
import { createStreamingObservable } from "../services/core/streaming.service";
import { OLLAMA_API_PORT } from "../shared/utils/constants";
import { OllamaModelInfo } from "@models/settings.model";

interface OllamaMessage {
  role: "user" | "assistant" | "system";
  content: string;
}

export interface OllamaChatBody {
  model: string;
  messages: OllamaMessage[];
  stream: boolean;
}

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
    this.logger.debug("OllamaProvider: Initialized", "OllamaProvider");
  }

  protected getDefaultEndpoint(): string {
    return `http://127.0.0.1:${OLLAMA_API_PORT}`;
  }

  protected override getFallbackModel(): string {
    return "llama2";
  }

  protected override getHeaders(): Record<string, string> {
    return { "Content-Type": "application/json" };
  }

  protected override buildChatBody(prompt: string, options?: AIOptions): OllamaChatBody {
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

  override stream(prompt: string, options?: AIOptions): Observable<string> {
    this.logger.debug("stream: Starting streaming request", "OllamaProvider");
    if (!this.validateConfig()) {
      this.logger.error("stream: Provider not properly configured", "OllamaProvider");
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
    this.logger.debug("listModels: Fetching available models", "OllamaProvider");
    try {
      const endpoint = `${this.getEndpoint()}/api/tags`;
      const response = await fetch(endpoint, {
        method: "GET",
        headers: this.getHeaders(),
      });

      if (!response.ok) {
        this.logger.error(`listModels: HTTP error ${response.status}`, "OllamaProvider");
        return [];
      }

      const data = await response.json();
      const models = data.models?.map((m: OllamaModelInfo) => m.name) || [];
      this.logger.debug(`listModels: Found ${models.length} models`, "OllamaProvider");
      return models;
    } catch (error) {
      this.logger.error("listModels: Failed to fetch models", "OllamaProvider", error);
      return [];
    }
  }

  override validateConfig(): boolean {
    return !!this.config.endpoint && this.config.models.length > 0;
  }
}
