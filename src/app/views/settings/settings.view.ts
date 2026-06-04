/* sys lib */
import { Component, OnInit, ChangeDetectorRef } from "@angular/core";
import { CommonModule } from "@angular/common";
import { FormsModule } from "@angular/forms";

/* materials */
import { MatFormFieldModule } from "@angular/material/form-field";
import { MatSelectModule } from "@angular/material/select";
import { MatTabsModule } from "@angular/material/tabs";
import { MatInputModule } from "@angular/material/input";
import { MatIconModule } from "@angular/material/icon";
import { MatButtonModule } from "@angular/material/button";
import { MatExpansionModule } from "@angular/material/expansion";
import { MatSlideToggleModule } from "@angular/material/slide-toggle";

/* models */
import { Response } from "@models/response.model";
import { LocalModel } from "@models/setting.model";

/* services */
import { ThemeService } from "@services/theme.service";
import { SettingsService } from "@services/settings.service";
import { BackendSyncService } from "./backend-sync.service";

/* mixins */
import { SettingsListenerMixin } from "@mixins/settings-listener.mixin";
import { ApiKeyInputComponent } from "@components/api-key-input/api-key-input.component";
import { SettingsFormState, createInitialFormState } from "./form-state";

@Component({
  selector: "app-settings",
  standalone: true,
  imports: [
    CommonModule,
    FormsModule,
    MatFormFieldModule,
    MatSelectModule,
    MatTabsModule,
    MatInputModule,
    MatIconModule,
    MatButtonModule,
    MatExpansionModule,
    MatSlideToggleModule,
    ApiKeyInputComponent,
  ],
  templateUrl: "./settings.view.html",
})
export class Settings extends SettingsListenerMixin(Object) implements OnInit {
  currentTheme: "light" | "dark" = "light";

  formState: SettingsFormState = createInitialFormState();

  private backendSync: BackendSyncService;

  constructor(
    private themeService: ThemeService,
    private settingsService: SettingsService,
    private cdr: ChangeDetectorRef
  ) {
    super();
    this.backendSync = new BackendSyncService(this.settingsService, this.themeService);
  }

  get availableAIs(): string[] {
    return this.formState.availableAIs;
  }
  get availableVlms(): string[] {
    return this.formState.availableVlms;
  }
  get availableTTSs(): string[] {
    return this.formState.availableTTSs;
  }
  get availableSTTs(): string[] {
    return this.formState.availableSTTs;
  }

  get selectedAIIndex(): number {
    return this.formState.selectedAIIndex;
  }
  set selectedAIIndex(v: number) {
    this.formState.selectedAIIndex = v;
  }
  get selectedVlmIndex(): number {
    return this.formState.selectedVlmIndex;
  }
  set selectedVlmIndex(v: number) {
    this.formState.selectedVlmIndex = v;
  }
  get selectedTTSIndex(): number {
    return this.formState.selectedTTSIndex;
  }
  set selectedTTSIndex(v: number) {
    this.formState.selectedTTSIndex = v;
  }
  get selectedSTTIndex(): number {
    return this.formState.selectedSTTIndex;
  }
  set selectedSTTIndex(v: number) {
    this.formState.selectedSTTIndex = v;
  }

  get selectedAI(): string {
    return this.formState.selectedAI;
  }
  set selectedAI(v: string) {
    this.formState.selectedAI = v;
  }
  get selectedVlm(): string {
    return this.formState.selectedVlm;
  }
  set selectedVlm(v: string) {
    this.formState.selectedVlm = v;
  }
  get selectedTTS(): string {
    return this.formState.selectedTTS;
  }
  set selectedTTS(v: string) {
    this.formState.selectedTTS = v;
  }
  get selectedSTT(): string {
    return this.formState.selectedSTT;
  }
  set selectedSTT(v: string) {
    this.formState.selectedSTT = v;
  }

  get openAiApiKey(): string {
    return this.formState.openAiApiKey;
  }
  set openAiApiKey(v: string) {
    this.formState.openAiApiKey = v;
  }
  get googleGeminiApiKey(): string {
    return this.formState.googleGeminiApiKey;
  }
  set googleGeminiApiKey(v: string) {
    this.formState.googleGeminiApiKey = v;
  }
  get anthropicApiKey(): string {
    return this.formState.anthropicApiKey;
  }
  set anthropicApiKey(v: string) {
    this.formState.anthropicApiKey = v;
  }
  get grokApiKey(): string {
    return this.formState.grokApiKey;
  }
  set grokApiKey(v: string) {
    this.formState.grokApiKey = v;
  }
  get deepseekApiKey(): string {
    return this.formState.deepseekApiKey;
  }
  set deepseekApiKey(v: string) {
    this.formState.deepseekApiKey = v;
  }
  get qwenApiKey(): string {
    return this.formState.qwenApiKey;
  }
  set qwenApiKey(v: string) {
    this.formState.qwenApiKey = v;
  }
  get lmStudioAddress(): string {
    return this.formState.lmStudioAddress;
  }
  set lmStudioAddress(v: string) {
    this.formState.lmStudioAddress = v;
  }
  get vlmLmStudioAddress(): string {
    return this.formState.vlmLmStudioAddress;
  }
  set vlmLmStudioAddress(v: string) {
    this.formState.vlmLmStudioAddress = v;
  }
  get ollamaAddress(): string {
    return this.formState.ollamaAddress;
  }
  set ollamaAddress(v: string) {
    this.formState.ollamaAddress = v;
  }
  get selectedOllamaModel(): string {
    return this.formState.selectedOllamaModel;
  }
  set selectedOllamaModel(v: string) {
    this.formState.selectedOllamaModel = v;
  }
  get availableOllamaModels(): string[] {
    return this.formState.availableOllamaModels;
  }
  set availableOllamaModels(v: string[]) {
    this.formState.availableOllamaModels = v;
  }

  get localTtsAddress(): string {
    return this.formState.localTtsAddress;
  }
  set localTtsAddress(v: string) {
    this.formState.localTtsAddress = v;
  }

  get localSttModels(): LocalModel[] {
    return this.formState.localSttModels;
  }
  set localSttModels(v: LocalModel[]) {
    this.formState.localSttModels = v;
  }
  get selectedVoiceLanguage(): string {
    return this.formState.selectedVoiceLanguage;
  }
  set selectedVoiceLanguage(v: string) {
    this.formState.selectedVoiceLanguage = v;
  }
  get currentModelPath(): string {
    return this.formState.currentModelPath;
  }
  set currentModelPath(v: string) {
    this.formState.currentModelPath = v;
  }
  get wakeWord(): string {
    return this.formState.wakeWord;
  }
  set wakeWord(v: string) {
    this.formState.wakeWord = v;
  }
  get listeningTimeoutSeconds(): number {
    return this.formState.listeningTimeoutSeconds;
  }
  set listeningTimeoutSeconds(v: number) {
    this.formState.listeningTimeoutSeconds = v;
  }
  get listenToAppAudio(): boolean {
    return this.formState.listenToAppAudio;
  }
  set listenToAppAudio(v: boolean) {
    this.formState.listenToAppAudio = v;
  }
  get listeningMode(): "microphone" | "microphone_apps" | "apps_only" {
    return this.formState.listeningMode;
  }
  set listeningMode(v: "microphone" | "microphone_apps" | "apps_only") {
    this.formState.listeningMode = v;
  }
  get characterWindowEnabled(): boolean {
    return this.formState.characterWindowEnabled;
  }
  set characterWindowEnabled(v: boolean) {
    this.formState.characterWindowEnabled = v;
  }
  get debugWindowEnabled(): boolean {
    return this.formState.debugWindowEnabled;
  }
  set debugWindowEnabled(v: boolean) {
    this.formState.debugWindowEnabled = v;
  }
  get tauriSttUseDevice(): string {
    return this.formState.tauriSttUseDevice;
  }
  set tauriSttUseDevice(v: string) {
    this.formState.tauriSttUseDevice = v;
  }
  get availableTauriSttInputDevices(): string[] {
    return this.formState.availableTauriSttInputDevices;
  }
  set availableTauriSttInputDevices(v: string[]) {
    this.formState.availableTauriSttInputDevices = v;
  }

  async ngOnInit(): Promise<void> {
    this.currentTheme = this.themeService.getCurrentTheme();
    await this.loadSettingsFromBackend();
    await this.loadTauriSttInputDevices();
    await this.startSettingsSubscription();
  }

  async startSettingsSubscription(): Promise<void> {
    this.setupSettingsListener(this.settingsService, this.themeService, (settings) => {
      if (settings && typeof settings === "object") {
        this.formState.debugWindowEnabled = settings.debugWindowEnabled || false;
        this.formState.characterWindowEnabled = settings.characterWindowEnabled || false;
        this.cdr.detectChanges();
      }
    });

    await this.settingsService.listenersWindows();
  }

  ngOnDestroy(): void {
    this.cleanupSettingsListener(this.settingsService);
  }

  async loadSettingsFromBackend(): Promise<void> {
    await this.backendSync.loadSettings(this.formState);
    this.currentTheme = this.formState.currentTheme;
    this.backendSync.updateIndices(this.formState);
    await this.loadOllamaModels();
  }

  updateIndices(): void {
    this.backendSync.updateIndices(this.formState);
  }

  async loadTauriSttInputDevices(): Promise<void> {
    await this.backendSync.loadTauriSttInputDevices(this.formState);
  }

  async toggleTheme(): Promise<void> {
    this.themeService.toggleTheme();
    this.currentTheme = this.themeService.getCurrentTheme();
    await this.sendSettingsToBackend();
  }

  async onAIChange(): Promise<void> {
    this.formState.selectedAI = this.formState.availableAIs[this.formState.selectedAIIndex];
    await this.sendSettingsToBackend();
  }

  async onVlmChange(): Promise<void> {
    this.formState.selectedVlm = this.formState.availableVlms[this.formState.selectedVlmIndex];
    await this.sendSettingsToBackend();
  }

  async onTTSChange(): Promise<void> {
    this.formState.selectedTTS = this.formState.availableTTSs[this.formState.selectedTTSIndex];
    await this.sendSettingsToBackend();
  }

  async onSTTChange(): Promise<void> {
    this.formState.selectedSTT = this.formState.availableSTTs[this.formState.selectedSTTIndex];
    await this.sendSettingsToBackend();
  }

  async onVoiceLanguageChange(): Promise<void> {
    this.formState.currentModelPath =
      this.backendSync.getCurrentLocalModelPath(this.formState) || "";
    await this.sendSettingsToBackend();
  }

  async onSettingChange(): Promise<void> {
    await this.sendSettingsToBackend();
  }

  async loadOllamaModels(): Promise<void> {
    await this.backendSync.loadOllamaModels(this.formState);
  }

  getCurrentLocalModelPath(): string | null {
    return this.backendSync.getCurrentLocalModelPath(this.formState);
  }

  async onModelPathChange(): Promise<void> {
    if (this.formState.selectedVoiceLanguage && this.formState.currentModelPath) {
      const existingIndex = this.formState.localSttModels.findIndex(
        (m) => m.language === this.formState.selectedVoiceLanguage
      );
      if (existingIndex >= 0) {
        this.formState.localSttModels[existingIndex].path = this.formState.currentModelPath;
      } else {
        this.formState.localSttModels.push({
          language: this.formState.selectedVoiceLanguage,
          path: this.formState.currentModelPath,
        });
      }
      await this.onSettingChange();
    }
  }

  async sendSettingsToBackend(): Promise<Response> {
    return this.backendSync.sendSettings(this.formState);
  }

  async openFolderDialog(): Promise<void> {
    try {
      const selected = await this.settingsService.openFolderDialog(
        this.formState.currentModelPath || undefined
      );
      if (selected) {
        this.formState.currentModelPath = selected;
        this.onModelPathChange();
      }
    } catch (error) {
      console.error("Error opening folder dialog:", error);
    }
  }

  async openTtsFileDialog(): Promise<void> {
    try {
      const selected = await this.settingsService.openFileDialog(
        this.formState.localTtsAddress || undefined
      );
      if (selected) {
        this.formState.localTtsAddress = selected;
        await this.onSettingChange();
      }
    } catch (error) {
      console.error("Error opening TTS file dialog:", error);
    }
  }
}
