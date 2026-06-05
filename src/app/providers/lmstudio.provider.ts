import { Injectable } from "@angular/core";
import { Observable, throwError } from "rxjs";
import { BaseProvider } from "./base-provider";
import { ProviderConfig, AIOptions, ProviderCapability } from "./types";
import { createStreamingObservable } from "../services/core/streaming.service";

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
  }

  protected getDefaultEndpoint(): string {
    return "http://127.0.0.1:1234/v1";
  }

  async complete(prompt: string, options?: AIOptions): Promise<string> {
    if (!this.validateConfig()) {
      throw new Error("LM Studio provider not properly configured");
    }

    const endpoint = `${this.getEndpoint()}/chat/completions`;
    const model = options?.model || this.config.models[0] || "local-model";

    const body = {
      model,
      messages: [{ role: "user", content: prompt }],
      temperature: options?.temperature ?? 0.7,
      max_tokens: options?.maxTokens ?? 2048,
      stream: false,
    };

    try {
      const response = await fetch(endpoint, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(body),
      });

      if (!response.ok) {
        const error = await response.text();
        throw new Error(`LM Studio API error: ${response.status} - ${error}`);
      }

      const data = await response.json();
      return data.choices?.[0]?.message?.content || "";
    } catch (error) {
      console.error("[LMStudioProvider] Complete error:", error);
      throw error;
    }
  }

  override stream(prompt: string, options?: AIOptions): Observable<string> {
    if (!this.validateConfig()) {
      return throwError(() => new Error("LM Studio provider not properly configured"));
    }

    const endpoint = `${this.getEndpoint()}/chat/completions`;
    const model = options?.model || this.config.models[0] || "local-model";

    const body = {
      model,
      messages: [{ role: "user", content: prompt }],
      temperature: options?.temperature ?? 0.7,
      max_tokens: options?.maxTokens ?? 2048,
      stream: true,
    };

    return createStreamingObservable({
      endpoint,
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(body),
      contentPath: "choices[0].delta.content",
    });
  }

  async listModels(): Promise<string[]> {
    try {
      const response = await fetch(`${this.getEndpoint()}/models`, {
        method: "GET",
      });

      if (!response.ok) {
        return [];
      }

      const data = await response.json();
      return data.data?.map((m: any) => m.id) || [];
    } catch {
      return [];
    }
  }

  override validateConfig(): boolean {
    return !!this.config.endpoint && this.config.models.length > 0;
  }
}
