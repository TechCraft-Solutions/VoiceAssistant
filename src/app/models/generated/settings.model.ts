export interface SettingsLocalModel {
  language: string;
  path: string;
}

export interface SettingsModel {
  current_theme: string;
  selected_ai: string;
  selected_vlm: string;
  selected_tts: string;
  selected_stt: string;
  selected_voice_language: string;
  open_ai_api_key: string;
  google_gemini_api_key: string;
  anthropic_api_key: string;
  grok_api_key: string;
  deepseek_api_key: string;
  qwen_api_key: string;
  lm_studio_address: string;
  vlm_lm_studio_address: string;
  ollama_address: string;
  selected_ollama_model: string;
  local_tts_address: string;
  local_stt_models: SettingsLocalModel[];
  wake_word: string;
  listening_timeout_seconds: number;
  listen_to_app_audio: boolean;
  listening_mode: "microphone" | "microphone_apps" | "apps_only";
  app_audio_whitelist: string[];
  character_window_enabled: boolean;
  debug_window_enabled: boolean;
  tauri_stt_use_device: string;
}
