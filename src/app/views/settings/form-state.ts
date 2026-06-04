import { LocalModel } from "@models/setting.model";

export interface SettingsFormState {
  currentTheme: "light" | "dark";
  availableAIs: string[];
  availableVlms: string[];
  availableTTSs: string[];
  availableSTTs: string[];

  selectedAI: string;
  selectedAIIndex: number;
  selectedVlm: string;
  selectedVlmIndex: number;
  selectedTTS: string;
  selectedTTSIndex: number;
  selectedSTT: string;
  selectedSTTIndex: number;

  googleGeminiApiKey: string;
  vlmGoogleGeminiApiKey: string;
  openAiApiKey: string;
  anthropicApiKey: string;
  grokApiKey: string;
  deepseekApiKey: string;
  qwenApiKey: string;
  lmStudioAddress: string;
  vlmLmStudioAddress: string;
  ollamaAddress: string;
  selectedOllamaModel: string;
  availableOllamaModels: string[];

  googleTtsApiKey: string;
  localTtsAddress: string;

  localSttModels: LocalModel[];
  newModelLanguage: string;
  newModelPath: string;

  selectedVoiceLanguage: string;
  currentModelPath: string;
  wakeWord: string;
  listeningTimeoutSeconds: number;
  listenToAppAudio: boolean;
  listeningMode: "microphone" | "microphone_apps" | "apps_only";
  characterWindowEnabled: boolean;
  debugWindowEnabled: boolean;
  tauriSttUseDevice: string;
  availableTauriSttInputDevices: string[];
}

export function createInitialFormState(): SettingsFormState {
  return {
    currentTheme: "light" as const,
    availableAIs: [
      "OpenAI GPT",
      "Google Gemini",
      "Anthropic Claude",
      "Grok",
      "Deepseek",
      "Qwen",
      "LM Studio",
      "Ollama",
    ],
    availableVlms: ["Google Gemini", "LM Studio"],
    availableTTSs: ["Google TTS", "Local TTS"],
    availableSTTs: ["Google STT", "Local STT", "Tauri STT"],

    selectedAI: "OpenAI GPT",
    selectedAIIndex: 0,
    selectedVlm: "Google Gemini",
    selectedVlmIndex: 0,
    selectedTTS: "Google TTS",
    selectedTTSIndex: 0,
    selectedSTT: "Google STT",
    selectedSTTIndex: 0,

    googleGeminiApiKey: "",
    vlmGoogleGeminiApiKey: "",
    openAiApiKey: "",
    anthropicApiKey: "",
    grokApiKey: "",
    deepseekApiKey: "",
    qwenApiKey: "",
    lmStudioAddress: "",
    vlmLmStudioAddress: "",
    ollamaAddress: "",
    selectedOllamaModel: "",
    availableOllamaModels: [],

    googleTtsApiKey: "",
    localTtsAddress: "",

    localSttModels: [],
    newModelLanguage: "English",
    newModelPath: "",

    selectedVoiceLanguage: "English",
    currentModelPath: "",
    wakeWord: "ella",
    listeningTimeoutSeconds: 30,
    listenToAppAudio: false,
    listeningMode: "microphone",
    characterWindowEnabled: false,
    debugWindowEnabled: false,
    tauriSttUseDevice: "",
    availableTauriSttInputDevices: [],
  };
}
