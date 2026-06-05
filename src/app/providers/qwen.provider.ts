import { Injectable } from "@angular/core";
import { Observable, throwError } from "rxjs";
import { BaseProvider } from "./base-provider";
import { ProviderConfig, AIOptions, ProviderCapability } from "./types";
import { createStreamingObservable } from "../services/core/streaming.service";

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
  }

  protected getDefaultEndpoint(): string {
    return "https://dashscope.aliyuncs.com/compatible-mode/v1";
  }

  async complete(prompt: string, options?: AIOptions): Promise<string> {
    if (!this.validateConfig()) {
      throw new Error("Qwen provider not properly configured");
    }

    const endpoint = `${this.getEndpoint()}/chat/completions`;
    const model = options?.model || this.config.models[0] || "qwen-turbo";

    const body = {
      model,
      messages: [{ role: "user", content: prompt }],
      temperature: options?.temperature ?? 0.7,
      max_tokens: options?.maxTokens ?? 2048,
    };

    try {
      const response = await fetch(endpoint, {
        method: "POST",
        headers: {
          ...this.getHeaders(),
          Authorization: `Bearer ${this.config.apiKey}`,
        },
        body: JSON.stringify(body),
      });

      if (!response.ok) {
        const error = await response.text();
        throw new Error(`Qwen API error: ${response.status} - ${error}`);
      }

      const data = await response.json();
      return data.choices?.[0]?.message?.content || "";
    } catch (error) {
      console.error("[QwenProvider] Complete error:", error);
      throw error;
    }
  }

  override stream(prompt: string, options?: AIOptions): Observable<string> {
    if (!this.validateConfig()) {
      return throwError(() => new Error("Qwen provider not properly configured"));
    }

    const endpoint = `${this.getEndpoint()}/chat/completions`;
    const model = options?.model || this.config.models[0] || "qwen-turbo";

    const body = {
      model,
      messages: [{ role: "user", content: prompt }],
      temperature: options?.temperature ?? 0.7,
      max_tokens: options?.maxTokens ?? 2048,
      stream: true,
    };

    return createStreamingObservable({
      endpoint,
      headers: {
        ...this.getHeaders(),
        Authorization: `Bearer ${this.config.apiKey}`,
      },
      body: JSON.stringify(body),
      contentPath: "choices[0].delta.content",
    });
  }
}
