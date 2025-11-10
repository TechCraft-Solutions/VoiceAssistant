export interface LocalModel {
  language: string;
  path: string;
}

export interface SettingsData {
  currentTheme: "light" | "dark";
  selectedAI: string;
  selectedVlm: string;
  selectedTTS: string;
  selectedSTT: string;
  selectedVoiceLanguage: string;
  googleGeminiApiKey: string;
  vlmGoogleGeminiApiKey: string;
  lmStudioAddress: string;
  vlmLmStudioAddress: string;
  ollamaAddress: string;
  selectedOllamaModel: string;
  googleTtsApiKey: string;
  localTtsAddress: string;
  characterAiTtsUserToken: string;
  characterAiTtsCharacterId: string;
  localSttModels: LocalModel[];
  wakeWord: string;
  listeningTimeoutSeconds: number;
}
