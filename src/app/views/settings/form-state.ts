import { SettingsLocalModel } from "@models/generated/settings.model";

export type VoskModelStatus = "not_found" | "ready" | "downloading" | "error";

export interface VoskModelInfo {
  status: VoskModelStatus;
  path: string;
  downloadProgress?: number;
  errorMessage?: string;
}

export interface SettingsFormState {
  current_theme: "light" | "dark";
  available_ais: string[];
  available_vlms: string[];
  available_ttss: string[];
  available_stts: string[];

  selected_ai: string;
  selected_ai_index: number;
  selected_vlm: string;
  selected_vlm_index: number;
  selected_tts: string;
  selected_tts_index: number;
  selected_stt: string;
  selected_stt_index: number;

  google_gemini_api_key: string;
  vlm_google_gemini_api_key: string;
  open_ai_api_key: string;
  anthropic_api_key: string;
  grok_api_key: string;
  deepseek_api_key: string;
  qwen_api_key: string;
  lm_studio_address: string;
  vlm_lm_studio_address: string;
  ollama_address: string;
  selected_ollama_model: string;
  available_ollama_models: string[];

  google_tts_api_key: string;
  local_tts_address: string;

  local_stt_models: SettingsLocalModel[];
  local_stt_model_path: string;
  new_model_language: string;
  new_model_path: string;

  vosk_model_status: {
    english: VoskModelStatus;
    russian: VoskModelStatus;
  };
  vosk_model_download_progress: number;

  selected_voice_language: string;
  current_model_path: string;
  wake_word: string;
  listening_timeout_seconds: number;
  listen_to_app_audio: boolean;
  listening_mode: "microphone" | "microphone_apps" | "apps_only";
  app_audio_whitelist: string[];
  character_window_enabled: boolean;
  debug_window_enabled: boolean;
  tauri_stt_use_device: string;
  available_tauri_stt_input_devices: string[];

  available_stt_models: string[];
  available_tts_models: string[];
  default_stt_path: string;
  default_tts_path: string;
}

export function createInitialFormState(): SettingsFormState {
  return {
    current_theme: "light" as const,
    available_ais: [
      "OpenAI GPT",
      "Google Gemini",
      "Anthropic Claude",
      "Grok",
      "Deepseek",
      "Qwen",
      "LM Studio",
      "Ollama",
    ],
    available_vlms: ["Google Gemini", "LM Studio"],
    available_ttss: ["Google TTS", "Local TTS"],
    available_stts: ["Google STT", "Local STT", "Tauri STT"],

    selected_ai: "OpenAI GPT",
    selected_ai_index: 0,
    selected_vlm: "Google Gemini",
    selected_vlm_index: 0,
    selected_tts: "Google TTS",
    selected_tts_index: 0,
    selected_stt: "Google STT",
    selected_stt_index: 0,

    google_gemini_api_key: "",
    vlm_google_gemini_api_key: "",
    open_ai_api_key: "",
    anthropic_api_key: "",
    grok_api_key: "",
    deepseek_api_key: "",
    qwen_api_key: "",
    lm_studio_address: "",
    vlm_lm_studio_address: "",
    ollama_address: "",
    selected_ollama_model: "",
    available_ollama_models: [],

    google_tts_api_key: "",
    local_tts_address: "",

    local_stt_models: [],
    local_stt_model_path: "",
    new_model_language: "English",
    new_model_path: "",

    vosk_model_status: {
      english: "not_found",
      russian: "not_found",
    },
    vosk_model_download_progress: 0,

    selected_voice_language: "English",
    current_model_path: "",
    wake_word: "ella",
    listening_timeout_seconds: 30,
    listen_to_app_audio: false,
    listening_mode: "microphone",
    app_audio_whitelist: [],
    character_window_enabled: false,
    debug_window_enabled: false,
    tauri_stt_use_device: "",
    available_tauri_stt_input_devices: [],

    available_stt_models: [],
    available_tts_models: [],
    default_stt_path: "",
    default_tts_path: "",
  };
}
