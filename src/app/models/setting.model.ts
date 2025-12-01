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
  openAiApiKey: string;
  googleGeminiApiKey: string;
  anthropicApiKey: string;
  grokApiKey: string;
  deepseekApiKey: string;
  qwenApiKey: string;
  lmStudioAddress: string;
  vlmLmStudioAddress: string;
  ollamaAddress: string;
  selectedOllamaModel: string;
  localTtsAddress: string;
  characterAiTtsUserToken: string;
  characterAiTtsCharacterId: string;
  localSttModels: LocalModel[];
  wakeWord: string;
  listeningTimeoutSeconds: number;
  listenToAppAudio: boolean;
  characterWindowEnabled: boolean;
  debugWindowEnabled: boolean;
}
