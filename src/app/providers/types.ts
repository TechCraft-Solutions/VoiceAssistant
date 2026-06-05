import { Observable } from "rxjs";

export interface ProviderConfig {
  id: string;
  name: string;
  apiKey?: string;
  endpoint?: string;
  models: string[];
  enabled: boolean;
}

export interface ProviderCapability {
  supportsStreaming: boolean;
  supportsVision: boolean;
  maxTokens: number;
}

export interface AIOptions {
  model?: string;
  temperature?: number;
  maxTokens?: number;
  stream?: boolean;
}

export interface AIProvider {
  complete(prompt: string, options?: AIOptions): Promise<string>;
  stream?(prompt: string, options?: AIOptions): Observable<string>;
  validateConfig(): boolean;
  testConnection(): Promise<boolean>;
}

export interface VLMProvider {
  processFrame(imageData: string, prompt: string, options?: AIOptions): Promise<string>;
  validateConfig(): boolean;
}

export interface TTSProvider {
  speak(text: string, options?: TTSOptions): Promise<void>;
  validateConfig(): boolean;
}

export interface TTSOptions {
  voice?: string;
  speed?: number;
  language?: string;
}

export interface STTProvider {
  recognize(audioData: ArrayBuffer, options?: STTOptions): Promise<string>;
  validateConfig(): boolean;
}

export interface STTOptions {
  language?: string;
}

export type ProviderType = "ai" | "vlm" | "tts" | "stt";
export type ProviderId =
  | "openai"
  | "gemini"
  | "anthropic"
  | "grok"
  | "deepseek"
  | "qwen"
  | "ollama"
  | "lmstudio";
