import { Injectable } from "@angular/core";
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

  async complete(prompt: string, options?: AIOptions): Promise<string> {
    if (!this.validateConfig()) {
      throw new Error("Ollama provider not properly configured");
    }

    const endpoint = `${this.getEndpoint()}/api/chat`;
    const model = options?.model || this.config.models[0] || "llama2";

    const body = {
      model,
      messages: [{ role: "user", content: prompt }],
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
        throw new Error(`Ollama API error: ${response.status} - ${error}`);
      }

      const data = await response.json();
      return data.message?.content || "";
    } catch (error) {
      console.error("[OllamaProvider] Complete error:", error);
      throw error;
    }
  }

  override stream(prompt: string, options?: AIOptions): Observable<string> {
    if (!this.validateConfig()) {
      return throwError(() => new Error("Ollama provider not properly configured"));
    }

    const endpoint = `${this.getEndpoint()}/api/chat`;
    const model = options?.model || this.config.models[0] || "llama2";

    const body = {
      model,
      messages: [{ role: "user", content: prompt }],
      stream: true,
    };

    return createStreamingObservable({
      endpoint,
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(body),
      contentPath: "message.content",
      doneMarker: "",
      dataPrefix: "",
    });
  }

  async listModels(): Promise<string[]> {
    try {
      const endpoint = `${this.getEndpoint()}/api/tags`;
      const response = await fetch(endpoint, {
        method: "GET",
        headers: { "Content-Type": "application/json" },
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
