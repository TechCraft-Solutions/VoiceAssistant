import { Injectable, signal, computed } from "@angular/core";
import { SettingsModel } from "@entities/generated/settings.model";
import { Language } from "@entities/generated/settings.model";

export interface SettingsState extends Partial<SettingsModel> {
  selected_ai_index?: number;
  selected_vlm_index?: number;
  selected_tts_index?: number;
  selected_stt_index?: number;
}

@Injectable({ providedIn: "root" })
export class SettingsStore {
  private _settings = signal<SettingsState>({});
  private _selectedAiIndex = signal<number>(0);
  private _selectedVlmIndex = signal<number>(0);
  private _selectedTtsIndex = signal<number>(0);
  private _selectedSttIndex = signal<number>(0);
  private _selectedVoiceLanguage = signal<Language>("en");
  private _localSttModels = signal<{ language: Language; path: string }[]>([]);
  private _localTtsAddress = signal<string>("");

  state = computed(() => this._settings());

  setSettings(settings: unknown): void {
    this._settings.set(settings as SettingsState);
  }

  updateSettings(settings: SettingsModel): void {
    this._settings.update((s) => ({ ...s, ...settings }));
  }

  updateTheme(theme: "light" | "dark"): void {
    this._settings.update((s) => ({ ...s, current_theme: theme }));
  }

  updateAiSelection(index: number): void {
    this._selectedAiIndex.set(index);
  }

  updateVlmSelection(index: number): void {
    this._selectedVlmIndex.set(index);
  }

  updateTtsSelection(index: number): void {
    this._selectedTtsIndex.set(index);
  }

  updateSttSelection(index: number): void {
    this._selectedSttIndex.set(index);
  }

  updateVoiceLanguage(language: Language): void {
    this._selectedVoiceLanguage.set(language);
  }

  updateLocalSttModelPath(language: Language, path: string): void {
    this._localSttModels.update((models) => {
      const idx = models.findIndex((m) => m.language === language);
      if (idx >= 0) {
        const updated = [...models];
        updated[idx] = { language, path };
        return updated;
      }
      return [...models, { language, path }];
    });
  }

  updateLocalTtsAddress(address: string): void {
    this._localTtsAddress.set(address);
  }
}
