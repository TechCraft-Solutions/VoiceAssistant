import { Observable, throwError } from "rxjs";
import { inject } from "@angular/core";
import { ProviderCapability, ProviderConfig, AIOptions } from "./types";
import { createStreamingObservable } from "../services/core/streaming.service";
import { LoggingService } from "../services/logging.service";

export abstract class BaseProvider implements AIProvider {
  abstract readonly config: ProviderConfig;
  abstract readonly capabilities: ProviderCapability;
  protected logger = inject(LoggingService);

  complete(prompt: string, options?: AIOptions): Promise<string> {
    return this.executeComplete(
      prompt,
      options,
      () => `${this.getEndpoint()}${this.getChatEndpoint()}`,
      (p, o) => this.buildChatBody(p, o)
    );
  }

  stream(prompt: string, options?: AIOptions): Observable<string> {
    if (!this.validateConfig()) {
      return throwError(
        () => new Error(`${this.getProviderName()} provider not properly configured`)
      );
    }

    const endpoint = `${this.getEndpoint()}${this.getChatEndpoint()}`;
    const body = { ...this.buildChatBody(prompt, options), stream: true };

    return createStreamingObservable({
      endpoint,
      headers: this.getHeaders(),
      body: JSON.stringify(body),
      contentPath: this.getStreamingContentPath(),
    });
  }

  validateConfig(): boolean {
    return this.config.models.length > 0;
  }

  async testConnection(): Promise<boolean> {
    try {
      const result = await this.complete("test");
      return result.length > 0;
    } catch {
      return false;
    }
  }

  protected getEndpoint(): string {
    return this.config.endpoint || this.getDefaultEndpoint();
  }

  protected abstract getDefaultEndpoint(): string;

  protected getDefaultModel(options?: AIOptions): string {
    return options?.model || this.config.models[0] || this.getFallbackModel();
  }

  protected getFallbackModel(): string {
    return "default";
  }

  protected getHeaders(): Record<string, string> {
    const headers: Record<string, string> = {
      "Content-Type": "application/json",
    };

    if (this.config.apiKey) {
      headers["Authorization"] = `Bearer ${this.config.apiKey}`;
    }

    return headers;
  }

  protected buildChatBody(prompt: string, options?: AIOptions): Record<string, unknown> {
    const model = this.getDefaultModel(options);
    return {
      model,
      messages: [{ role: "user", content: prompt }],
      temperature: options?.temperature ?? 0.7,
      max_tokens: options?.maxTokens ?? 2048,
    };
  }

  protected getChatEndpoint(): string {
    return "/chat/completions";
  }

  protected getResponseContentPath(): string {
    return "choices[0].message.content";
  }

  protected getStreamingContentPath(): string {
    return "choices[0].delta.content";
  }

  protected getStreamingConfig(): {
    contentPath: string;
    doneMarker?: string;
    dataPrefix?: string;
  } {
    return {
      contentPath: this.getStreamingContentPath(),
    };
  }

  protected parseResponse(data: unknown): string {
    const path = this.getResponseContentPath();
    const parts = path.split(/[.\[\]]/).filter(Boolean);
    let result: unknown = data;
    for (const part of parts) {
      if (result == null) return "";
      result = (result as Record<string, unknown>)[part];
    }
    return (result as string) || "";
  }

  protected async executeRequest(
    endpoint: string,
    headers: Record<string, string>,
    body: Record<string, unknown>
  ): Promise<unknown> {
    const response = await fetch(endpoint, {
      method: "POST",
      headers,
      body: JSON.stringify(body),
    });

    if (!response.ok) {
      const error = await response.text();
      throw new Error(`${this.constructor.name} API error: ${response.status} - ${error}`);
    }

    return response.json();
  }

  protected async executeComplete(
    prompt: string,
    options: AIOptions | undefined,
    buildEndpoint: () => string,
    buildBody: (prompt: string, options?: AIOptions) => Record<string, unknown>
  ): Promise<string> {
    if (!this.validateConfig()) {
      throw new Error(`${this.getProviderName()} provider not properly configured`);
    }

    const endpoint = buildEndpoint();
    const body = buildBody(prompt, options);

    try {
      const data = await this.executeRequest(endpoint, this.getHeaders(), body);
      return this.parseResponse(data);
    } catch (error) {
      this.logError("Complete", error);
      throw error;
    }
  }

  protected getProviderName(): string {
    return this.constructor.name.replace("Provider", "");
  }

  protected logError(context: string, error: unknown): void {
    this.logger.error(
      error instanceof Error ? error.message : String(error),
      this.getProviderName(),
      error
    );
  }
}

export interface AIProvider {
  complete(prompt: string, options?: AIOptions): Promise<string>;
  stream?(prompt: string, options?: AIOptions): Observable<string>;
  validateConfig(): boolean;
  testConnection(): Promise<boolean>;
}
