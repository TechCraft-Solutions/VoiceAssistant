export type Language = "English" | "Russian";

export type STTType = "Local" | "Gemini";

export interface LocalModel {
  language: Language;
  path: string;
}

export interface VoiceConfig {
  selected_stt: STTType;
  selected_language: Language;
  local_models: LocalModel[];
  wake_word: string;
  listening_timeout_seconds: number;
  app_audio_whitelist: string[];
  tauri_stt_use_device: string | null;
}
