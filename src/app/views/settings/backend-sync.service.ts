import { Response } from "@models/response.model";
import { SettingsService } from "@services/settings.service";
import { ThemeService } from "@services/theme.service";
import { SettingsFormState } from "./form-state";

export class BackendSyncService {
  constructor(
    private settingsService: SettingsService,
    private themeService: ThemeService
  ) {}

  async loadSettings(state: SettingsFormState): Promise<void> {
    const settings = await this.settingsService.loadSettings();
    state.currentTheme = settings.currentTheme;
    state.selectedAI = settings.selectedAI;
    state.selectedVlm = settings.selectedVlm || state.availableVlms[0];
    state.selectedTTS = settings.selectedTTS;
    state.selectedSTT = settings.selectedSTT || state.availableSTTs[0];
    state.selectedVoiceLanguage = settings.selectedVoiceLanguage;
    state.openAiApiKey = settings.openAiApiKey;
    state.googleGeminiApiKey = settings.googleGeminiApiKey;
    state.anthropicApiKey = settings.anthropicApiKey;
    state.grokApiKey = settings.grokApiKey;
    state.deepseekApiKey = settings.deepseekApiKey;
    state.qwenApiKey = settings.qwenApiKey;
    state.lmStudioAddress = settings.lmStudioAddress;
    state.vlmLmStudioAddress = settings.vlmLmStudioAddress;
    state.ollamaAddress = settings.ollamaAddress;
    state.selectedOllamaModel = settings.selectedOllamaModel || "";
    state.localTtsAddress = settings.localTtsAddress;
    state.localSttModels = settings.localSttModels || [];
    state.wakeWord = settings.wakeWord;
    state.listeningTimeoutSeconds = settings.listeningTimeoutSeconds;
    state.listenToAppAudio = settings.listenToAppAudio;
    state.listeningMode = settings.listeningMode || "microphone";
    state.characterWindowEnabled = settings.characterWindowEnabled;
    state.debugWindowEnabled = settings.debugWindowEnabled || false;
    state.tauriSttUseDevice = settings.tauriSttUseDevice || "";

    this.themeService.initializeTheme(settings.currentTheme);
  }

  updateIndices(state: SettingsFormState): void {
    state.selectedAIIndex = state.availableAIs.indexOf(state.selectedAI);
    if (state.selectedAIIndex === -1) {
      state.selectedAIIndex = 0;
      state.selectedAI = state.availableAIs[0];
    }
    state.selectedVlmIndex = state.availableVlms.indexOf(state.selectedVlm);
    if (state.selectedVlmIndex === -1) {
      state.selectedVlmIndex = 0;
      state.selectedVlm = state.availableVlms[0];
    }
    state.selectedTTSIndex = state.availableTTSs.indexOf(state.selectedTTS);
    if (state.selectedTTSIndex === -1) {
      state.selectedTTSIndex = 0;
      state.selectedTTS = state.availableTTSs[0];
    }
    state.selectedSTTIndex = state.availableSTTs.indexOf(state.selectedSTT);
    if (state.selectedSTTIndex === -1) {
      state.selectedSTTIndex = 0;
      state.selectedSTT = state.availableSTTs[0];
    }
  }

  async sendSettings(state: SettingsFormState): Promise<Response> {
    const settingsResponse = this.settingsService.saveSettings({
      currentTheme: state.currentTheme,
      selectedAI: state.selectedAI,
      selectedVlm: state.selectedVlm,
      selectedTTS: state.selectedTTS,
      selectedSTT: state.selectedSTT,
      selectedVoiceLanguage: state.selectedVoiceLanguage,
      openAiApiKey: state.openAiApiKey,
      googleGeminiApiKey: state.googleGeminiApiKey,
      anthropicApiKey: state.anthropicApiKey,
      grokApiKey: state.grokApiKey,
      deepseekApiKey: state.deepseekApiKey,
      qwenApiKey: state.qwenApiKey,
      lmStudioAddress: state.lmStudioAddress,
      vlmLmStudioAddress: state.vlmLmStudioAddress,
      ollamaAddress: state.ollamaAddress,
      selectedOllamaModel: state.selectedOllamaModel,
      localTtsAddress: state.localTtsAddress,
      localSttModels: state.localSttModels,
      wakeWord: state.wakeWord,
      listeningTimeoutSeconds: state.listeningTimeoutSeconds,
      listenToAppAudio: state.listenToAppAudio,
      listeningMode: state.listeningMode,
      appAudioWhitelist: [],
      characterWindowEnabled: state.characterWindowEnabled,
      debugWindowEnabled: state.debugWindowEnabled,
      tauriSttUseDevice: state.tauriSttUseDevice,
    });

    if ((window as any).__TAURI__) {
      const { emit } = await import("@tauri-apps/api/event");
      const settings = await this.settingsService.loadSettings();
      await emit("settings-changed", settings);
    }

    return settingsResponse;
  }

  async loadOllamaModels(state: SettingsFormState): Promise<void> {
    try {
      state.availableOllamaModels = await this.settingsService.getOllamaAvailableModels();
    } catch (error) {
      console.error("Failed to load Ollama models:", error);
      state.availableOllamaModels = [];
    }
  }

  async loadTauriSttInputDevices(state: SettingsFormState): Promise<void> {
    try {
      state.availableTauriSttInputDevices = await this.settingsService.getTauriSttInputDevices();
    } catch (error) {
      console.error("Failed to load Tauri STT input devices:", error);
      state.availableTauriSttInputDevices = [];
    }
  }

  getCurrentLocalModelPath(state: SettingsFormState): string | null {
    const model = state.localSttModels.find((m) => m.language === state.selectedVoiceLanguage);
    return model ? model.path : null;
  }
}
