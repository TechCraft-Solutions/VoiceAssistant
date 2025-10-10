export interface SettingsData {
  currentTheme: "light" | "dark";
  selectedAI: string;
  selectedTTS: string;
  googleGeminiApiKey: string;
  lmStudioAddress: string;
  ollamaAddress: string;
  selectedOllamaModel: string;
  googleTtsApiKey: string;
  localTtsAddress: string;
  characterAiTtsUserToken: string;
  characterAiTtsCharacterId: string;
  selectedVoiceLanguage: string;
  wakeWord: string;
  listeningTimeoutSeconds: number;
}
