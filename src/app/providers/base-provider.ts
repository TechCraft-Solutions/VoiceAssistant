import { Observable } from "rxjs";
import { ProviderCapability, ProviderConfig } from "./types";

export abstract class BaseProvider implements AIProvider {
  abstract readonly config: ProviderConfig;
  abstract readonly capabilities: ProviderCapability;

  abstract complete(prompt: string, options?: any): Promise<string>;
  stream?(prompt: string, options?: any): Observable<string>;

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

  protected getHeaders(): Record<string, string> {
    const headers: Record<string, string> = {
      "Content-Type": "application/json",
    };

    if (this.config.apiKey) {
      headers["Authorization"] = `Bearer ${this.config.apiKey}`;
    }

    return headers;
  }
}

export interface AIProvider {
  complete(prompt: string, options?: any): Promise<string>;
  stream?(prompt: string, options?: any): Observable<string>;
  validateConfig(): boolean;
  testConnection(): Promise<boolean>;
}
