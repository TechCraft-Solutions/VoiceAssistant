import { Observable, throwError } from "rxjs";
import { ProviderCapability, ProviderConfig, AIOptions } from "./types";
import { createStreamingObservable } from "../services/core/streaming.service";

export abstract class BaseProvider implements AIProvider {
  abstract readonly config: ProviderConfig;
  abstract readonly capabilities: ProviderCapability;

  abstract complete(prompt: string, options?: AIOptions): Promise<string>;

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

  protected buildChatBody(prompt: string, options?: AIOptions): Record<string, any> {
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

  protected parseResponse(data: any): string {
    const path = this.getResponseContentPath();
    const parts = path.split(/[.\[\]]/).filter(Boolean);
    let result = data;
    for (const part of parts) {
      if (result == null) return "";
      result = result[part];
    }
    return result || "";
  }

  protected async executeRequest(
    endpoint: string,
    headers: Record<string, string>,
    body: Record<string, any>
  ): Promise<any> {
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
    buildBody: (prompt: string, options?: AIOptions) => Record<string, any>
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

  protected logError(context: string, error: any): void {
    console.error(`[${this.getProviderName()}] ${context} error:`, error);
  }
}

export interface AIProvider {
  complete(prompt: string, options?: AIOptions): Promise<string>;
  stream?(prompt: string, options?: AIOptions): Observable<string>;
  validateConfig(): boolean;
  testConnection(): Promise<boolean>;
}
