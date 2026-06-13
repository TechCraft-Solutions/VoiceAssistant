import { Observable, throwError } from "rxjs";
import { BaseProvider } from "./base-provider";
import { ProviderConfig, AIOptions, ProviderCapability } from "./types";
import { createStreamingObservable } from "../services/core/streaming.service";

interface GeminiPart {
  text: string;
}

interface GeminiContent {
  parts: GeminiPart[];
}

export interface GeminiBody {
  contents: GeminiContent[];
  generationConfig?: {
    temperature?: number;
    maxOutputTokens?: number;
  };
}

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
    this.logger.debug("GeminiProvider: Initialized", "GeminiProvider");
  }

  protected getDefaultEndpoint(): string {
    return "https://generativelanguage.googleapis.com/v1beta";
  }

  protected override getFallbackModel(): string {
    return "gemini-pro";
  }

  protected override getDefaultModel(options?: AIOptions): string {
    return options?.model || this.config.models[0] || "gemini-pro";
  }

  protected override getHeaders(): Record<string, string> {
    return { "Content-Type": "application/json" };
  }

  protected buildBody(prompt: string, options?: AIOptions): GeminiBody {
    const model = this.getDefaultModel(options);
    return {
      contents: [{ parts: [{ text: prompt }] }],
      generationConfig: {
        temperature: options?.temperature ?? 0.7,
        maxOutputTokens: options?.maxTokens ?? 2048,
      },
    };
  }

  protected override getChatEndpoint(): string {
    const model = this.getDefaultModel();
    return `/models/${model}:generateContent`;
  }

  protected override getResponseContentPath(): string {
    return "candidates[0].content.parts[0].text";
  }

  protected override getStreamingContentPath(): string {
    return "candidates[0].content.parts[0].text";
  }

  protected buildUrl(queryParams?: string): string {
    const endpoint = this.getEndpoint();
    const path = this.getChatEndpoint();
    const keyParam = this.config.apiKey ? `key=${this.config.apiKey}` : "";
    const params = queryParams ? `&${queryParams}` : "";
    return `${endpoint}${path}?${keyParam}${params}`;
  }

  override stream(prompt: string, options?: AIOptions): Observable<string> {
    if (!this.validateConfig()) {
      return throwError(() => new Error("Gemini provider not properly configured"));
    }

    const endpoint = this.buildUrl("stream=true");
    const body = this.buildBody(prompt, options);

    return createStreamingObservable({
      endpoint,
      headers: this.getHeaders(),
      body: JSON.stringify(body),
      contentPath: this.getStreamingContentPath(),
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
      const data = await this.executeRequest(endpoint, this.getHeaders(), body);
      return this.parseResponse(data);
    } catch (error) {
      this.logError("ProcessFrame", error);
      throw error;
    }
  }
}
