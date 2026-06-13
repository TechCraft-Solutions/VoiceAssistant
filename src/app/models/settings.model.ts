export interface AppSettings {
  voice: VoiceSettings;
  ai: AISettings;
  vlm: VLMSettings;
  theme: ThemeSettings;
}

export interface VoiceSettings {
  sttProvider: "google" | "vosk" | "tauri";
  ttsProvider: "google";
  language: string;
}

export interface AISettings {
  provider: string;
  apiKey?: string;
  endpoint?: string;
  model?: string;
}

export interface VLMSettings {
  provider: string;
  apiKey?: string;
  endpoint?: string;
  model?: string;
}

export interface ThemeSettings {
  current_theme: "light" | "dark";
}

export interface OllamaModelInfo {
  name: string;
}

export interface ThemeChangeEvent {
  payload?: {
    theme?: "light" | "dark";
  };
}
