import { Injectable, signal, computed, inject } from "@angular/core";
import { JsonDbService } from "./json-db.service";
import { Command } from "../../models/generated/command.model";
import { SettingsModel } from "../../models/generated/settings.model";
import { WindowInfo } from "../../models/app-selector.model";
import { LoggingService } from "@services/logging.service";

export interface ChatMessage {
  id: string;
  type: "request" | "response";
  text: string;
  timestamp: number;
}

@Injectable({ providedIn: "root" })
export class UnifiedStorageService {
  private logger = inject(LoggingService);
  private readonly _settings = signal<SettingsModel | null>(null);
  private readonly _commands = signal<Command[]>([]);
  private readonly _chatMessages = signal<ChatMessage[]>([]);
  private readonly _windowInfo = signal<WindowInfo[]>([]);

  readonly settings = this._settings.asReadonly();
  readonly commands = this._commands.asReadonly();
  readonly chatMessages = this._chatMessages.asReadonly();
  readonly windowInfo = this._windowInfo.asReadonly();

  readonly currentTheme = computed(() => this._settings()?.current_theme ?? "light");
  readonly selectedAiProvider = computed(() => this._settings()?.selected_ai ?? "ollama");
  readonly selectedVlmProvider = computed(() => this._settings()?.selected_vlm ?? "ollama");

  readonly enabledCommands = computed(() => this._commands().filter((c) => c.enabled));

  readonly enabledProgrammaticCommands = computed(() =>
    this._commands().filter((c) => c.enabled && c.is_programmatic)
  );

  constructor(private jsonDb: JsonDbService) {
    this.logger.debug("UnifiedStorageService: Initialized", "UnifiedStorageService");
  }

  async initialize(): Promise<void> {
    this.logger.debug("Initializing unified storage", "UnifiedStorageService");
    await this.jsonDb.initialize();
    await this.loadSettings();
    await this.loadCommands();
  }

  async loadSettings(forceReload = false): Promise<SettingsModel | null> {
    if (!forceReload && this._settings()) {
      return this._settings();
    }
    const settings = await this.jsonDb.read<SettingsModel>("settings");
    this._settings.set(settings);
    this.logger.debug("Settings loaded", "UnifiedStorageService");

    return settings;
  }

  async saveSettings(settings: SettingsModel): Promise<void> {
    this._settings.set(settings);
    await this.jsonDb.write("settings", settings);
    this.logger.debug("Settings saved", "UnifiedStorageService");
  }

  async loadCommands(): Promise<Command[]> {
    const data = await this.jsonDb.read<{ commands: Command[] }>("commands");
    this._commands.set(data.commands);
    this.logger.debug("Commands loaded", "UnifiedStorageService", { count: data.commands.length });
    return data.commands;
  }

  async saveCommands(commands: Command[]): Promise<void> {
    this._commands.set(commands);
    await this.jsonDb.write("commands", { commands });
    this.logger.debug("Commands saved", "UnifiedStorageService", { count: commands.length });
  }

  addChatMessage(type: "request" | "response", text: string): void {
    const message: ChatMessage = {
      id: `msg_${Date.now()}_${Math.random().toString(36).substring(2, 9)}`,
      type,
      text,
      timestamp: Date.now(),
    };
    this._chatMessages.update((msgs) => [...msgs, message]);
  }

  clearChatMessages(): void {
    this._chatMessages.set([]);
    this.logger.debug("Chat messages cleared", "UnifiedStorageService");
  }

  setWindowInfo(info: WindowInfo[]): void {
    this._windowInfo.set(info);
  }

  async initializeDefaults(): Promise<void> {
    await this.jsonDb.initialize();
  }
}
