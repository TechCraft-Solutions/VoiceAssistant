import { Injectable, signal, computed, inject } from "@angular/core";
import { JsonDbService } from "./json-db.service";
import { Command } from "@shared/models/command.model";
import { SettingsModel } from "@shared/models/settings.model";
import { WindowInfo } from "@models/app-selector.model";
import { LoggingService } from "@services/logging.service";
import { getLoggingService } from "@tauri-apps/logger";
import { SettingsStore } from "@stores/settings.store";
import { CommandStore } from "@stores/command.store";
import { MAX_CHAT_MESSAGES } from "@shared/utils/constants";

export interface ChatMessage {
  id: string;
  type: "request" | "response";
  text: string;
  timestamp: number;
}

@Injectable({ providedIn: "root" })
export class UnifiedStorageService {
  private logger = getLoggingService();
  private settingsStore = inject(SettingsStore);
  private commandStore = inject(CommandStore);

  private readonly _settings = signal<SettingsModel | null>(null);
  private readonly _commands = signal<Command[]>([]);
  private readonly _chatMessages = signal<ChatMessage[]>([]);
  private readonly _windowInfo = signal<WindowInfo[]>([]);
  private readonly _settingsLoaded = signal(false);
  private readonly _commandsLoaded = signal(false);

  readonly settings = this._settings.asReadonly();
  readonly commands = this._commands.asReadonly();
  readonly chatMessages = this._chatMessages.asReadonly();
  readonly windowInfo = this._windowInfo.asReadonly();
  readonly settingsLoaded = this._settingsLoaded.asReadonly();
  readonly commandsLoaded = this._commandsLoaded.asReadonly();

  readonly currentTheme = computed(() => this._settings()?.current_theme ?? "light");
  readonly selectedAiProvider = computed(() => this._settings()?.selected_ai ?? "ollama");
  readonly selectedVlmProvider = computed(() => this._settings()?.selected_vlm ?? "ollama");

  readonly enabledCommands = computed(() => this._commands().filter((c) => c.enabled));

  readonly enabledProgrammaticCommands = computed(() =>
    this._commands().filter((c) => c.enabled && c.is_programmatic)
  );

  constructor(private jsonDb: JsonDbService) {
    this.logger.debug("UnifiedStorageService: Initialized", { context: "UnifiedStorageService" });
  }

  async initialize(): Promise<void> {
    this.logger.debug("Initializing unified storage", { context: "UnifiedStorageService" });
    await this.jsonDb.initialize();
  }

  async initializeDefaults(): Promise<void> {
    await this.jsonDb.initialize();
  }

  async ensureSettingsLoaded(): Promise<SettingsModel | null> {
    if (this._settingsLoaded()) {
      return this._settings();
    }

    this.logger.debug("Hydrating settings from storage", { context: "UnifiedStorageService" });
    this._settingsLoaded.set(true);

    try {
      const settings = await this.jsonDb.read<SettingsModel>("settings");
      this._settings.set(settings);
      this.settingsStore.setSettings(settings!);
      this.logger.debug("Settings hydrated", { context: "UnifiedStorageService" });
      return settings;
    } catch (error) {
      this.logger.error("Failed to hydrate settings", error, { context: "UnifiedStorageService" });
      return null;
    }
  }

  async ensureCommandsLoaded(): Promise<Command[]> {
    if (this._commandsLoaded()) {
      return this._commands();
    }

    this.logger.debug("Hydrating commands from storage", { context: "UnifiedStorageService" });
    this._commandsLoaded.set(true);

    try {
      const data = await this.jsonDb.read<{ commands: Command[] }>("commands");
      this._commands.set(data?.commands || []);
      this.commandStore.setCommands(data?.commands || []);
      this.logger.debug("Commands hydrated", {
        context: "UnifiedStorageService",
        count: data?.commands?.length || 0,
      });
      return data?.commands || [];
    } catch (error) {
      this.logger.error("Failed to hydrate commands", error, { context: "UnifiedStorageService" });
      return [];
    }
  }

  async loadSettings(forceReload = false): Promise<SettingsModel | null> {
    if (!forceReload && this._settings()) {
      return this._settings();
    }
    return this.ensureSettingsLoaded();
  }

  async saveSettings(settings: SettingsModel): Promise<void> {
    this._settings.set(settings);
    this.settingsStore.setSettings(settings);
    await this.jsonDb.write("settings", settings);
    this.logger.debug("Settings saved", { context: "UnifiedStorageService" });
  }

  async loadCommands(): Promise<Command[]> {
    return this.ensureCommandsLoaded();
  }

  async saveCommands(commands: Command[]): Promise<void> {
    this._commands.set(commands);
    this.commandStore.setCommands(commands);
    await this.jsonDb.write("commands", { commands });
    this.logger.debug("Commands saved", { context: "UnifiedStorageService", count: commands.length });
  }

  addChatMessage(type: "request" | "response", text: string): void {
    const message: ChatMessage = {
      id: `msg_${Date.now()}_${Math.random().toString(36).substring(2, 9)}`,
      type,
      text,
      timestamp: Date.now(),
    };
    this._chatMessages.update((msgs) => [...msgs.slice(-(MAX_CHAT_MESSAGES - 1)), message]);
  }

  clearChatMessages(): void {
    this._chatMessages.set([]);
    this.logger.debug("Chat messages cleared", { context: "UnifiedStorageService" });
  }

  setWindowInfo(info: WindowInfo[]): void {
    this._windowInfo.set(info);
  }

  invalidateSettingsCache(): void {
    this._settingsLoaded.set(false);
    this.logger.debug("Settings cache invalidated", { context: "UnifiedStorageService" });
  }

  invalidateCommandsCache(): void {
    this._commandsLoaded.set(false);
    this.logger.debug("Commands cache invalidated", { context: "UnifiedStorageService" });
  }
}
