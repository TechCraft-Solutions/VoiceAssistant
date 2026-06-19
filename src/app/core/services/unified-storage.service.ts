import { Injectable, signal, computed } from "@angular/core";
import { JsonDbService } from "@services/json-db.service";
import { Command } from "@models/command.model";
import { SettingsModel } from "@models/generated/settings.model";
import { WindowInfo } from "@models/app-selector.model";
import { MAX_CHAT_MESSAGES } from "@shared/utils/constants";

export interface ChatMessage {
  id: string;
  type: "request" | "response";
  text: string;
  timestamp: number;
}

@Injectable({ providedIn: "root" })
export class UnifiedStorageService {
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

  constructor(private jsonDb: JsonDbService) {}

  async initialize(): Promise<void> {
    await this.jsonDb.initialize();
  }

  async initializeDefaults(): Promise<void> {
    await this.jsonDb.initialize();
  }

  async ensureSettingsLoaded(): Promise<SettingsModel | null> {
    if (this._settingsLoaded()) {
      return this._settings();
    }

    this._settingsLoaded.set(true);

    try {
      const settings = await this.jsonDb.read<SettingsModel>("settings");
      this._settings.set(settings);
      return settings;
    } catch (error) {
      return null;
    }
  }

  async ensureCommandsLoaded(): Promise<Command[]> {
    if (this._commandsLoaded()) {
      return this._commands();
    }

    this._commandsLoaded.set(true);

    try {
      const data = await this.jsonDb.read<{ commands: Command[] }>("commands");
      this._commands.set(data?.commands || []);
      return data?.commands || [];
    } catch (error) {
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
    await this.jsonDb.write("settings", settings);
  }

  async loadCommands(): Promise<Command[]> {
    return this.ensureCommandsLoaded();
  }

  async saveCommands(commands: Command[]): Promise<void> {
    this._commands.set(commands);
    await this.jsonDb.write("commands", { commands });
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
  }

  setWindowInfo(info: WindowInfo[]): void {
    this._windowInfo.set(info);
  }

  invalidateSettingsCache(): void {
    this._settingsLoaded.set(false);
  }

  invalidateCommandsCache(): void {
    this._commandsLoaded.set(false);
  }
}
