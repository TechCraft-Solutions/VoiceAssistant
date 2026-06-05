import { Observable, throwError } from "rxjs";
import { BaseProvider } from "./base-provider";
import { ProviderConfig, AIOptions, ProviderCapability } from "./types";
import { createStreamingObservable } from "../services/core/streaming.service";

export class GeminiProvider extends BaseProvider {
  readonly config: ProviderConfig;
  readonly capabilities: ProviderCapability = {
    supportsStreaming: true,
    supportsVision: true,
    maxTokens: 32768,
  };

  constructor(config: ProviderConfig) {
    super();
    this.config = { ...config, enabled: config.enabled ?? false };
  }

  protected getDefaultEndpoint(): string {
    return "https://generativelanguage.googleapis.com/v1beta";
  }

  async complete(prompt: string, options?: AIOptions): Promise<string> {
    if (!this.validateConfig()) {
      throw new Error("Gemini provider not properly configured");
    }

    const model = options?.model || this.config.models[0] || "gemini-pro";
    const endpoint = `${this.getEndpoint()}/models/${model}:generateContent?key=${this.config.apiKey}`;

    const body = {
      contents: [{ parts: [{ text: prompt }] }],
      generationConfig: {
        temperature: options?.temperature ?? 0.7,
        maxOutputTokens: options?.maxTokens ?? 2048,
      },
    };

    try {
      const response = await fetch(endpoint, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(body),
      });

      if (!response.ok) {
        const error = await response.text();
        throw new Error(`Gemini API error: ${response.status} - ${error}`);
      }

      const data = await response.json();
      return data.candidates?.[0]?.content?.parts?.[0]?.text || "";
    } catch (error) {
      console.error("[GeminiProvider] Complete error:", error);
      throw error;
    }
  }

  override stream(prompt: string, options?: AIOptions): Observable<string> {
    if (!this.validateConfig()) {
      return throwError(() => new Error("Gemini provider not properly configured"));
    }

    const model = options?.model || this.config.models[0] || "gemini-pro";
    const endpoint = `${this.getEndpoint()}/models/${model}:generateContent?key=${this.config.apiKey}&stream=true`;

    const body = {
      contents: [{ parts: [{ text: prompt }] }],
      generationConfig: {
        temperature: options?.temperature ?? 0.7,
        maxOutputTokens: options?.maxTokens ?? 2048,
      },
    };

    return createStreamingObservable({
      endpoint,
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(body),
      contentPath: "candidates[0].content.parts[0].text",
      doneMarker: "",
    });
  }

  async processFrame(imageData: string, prompt: string, options?: AIOptions): Promise<string> {
    if (!this.validateConfig()) {
      throw new Error("Gemini provider not properly configured");
    }

    const model =
      options?.model || this.config.models.find((m) => m.includes("vision")) || "gemini-pro-vision";
    const endpoint = `${this.getEndpoint()}/models/${model}:generateContent?key=${this.config.apiKey}`;

    const base64Data = imageData.replace(/^data:image\/\w+;base64,/, "");

    const body = {
      contents: [
        {
          parts: [{ text: prompt }, { inlineData: { mimeType: "image/jpeg", data: base64Data } }],
        },
      ],
      generationConfig: {
        temperature: options?.temperature ?? 0.7,
        maxOutputTokens: options?.maxTokens ?? 4096,
      },
    };

    try {
      const response = await fetch(endpoint, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(body),
      });

      if (!response.ok) {
        const error = await response.text();
        throw new Error(`Gemini API error: ${response.status} - ${error}`);
      }

      const data = await response.json();
      return data.candidates?.[0]?.content?.parts?.[0]?.text || "";
    } catch (error) {
      console.error("[GeminiProvider] ProcessFrame error:", error);
      throw error;
    }
  }
}
