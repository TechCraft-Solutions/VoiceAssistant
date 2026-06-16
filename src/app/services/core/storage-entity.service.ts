import { Injectable, signal } from "@angular/core";
import { Command } from "@shared/models/command.model";
import { SettingsModel } from "@shared/models/settings.model";
import { WindowInfo } from "@models/app-selector.model";

export interface ChatMessage {
  id: string;
  type: "request" | "response";
  text: string;
  timestamp: number;
}

@Injectable({ providedIn: "root" })
export class StorageEntityService {
  readonly settings = signal<SettingsModel | null>(null);
  readonly commands = signal<Command[]>([]);
  readonly chatMessages = signal<ChatMessage[]>([]);
  readonly windowInfo = signal<WindowInfo[]>([]);
  readonly settingsLoaded = signal(false);
  readonly commandsLoaded = signal(false);

  setSettings(settings: SettingsModel | null): void {
    this.settings.set(settings);
  }

  getSettings(): SettingsModel | null {
    return this.settings();
  }

  setCommands(commands: Command[]): void {
    this.commands.set(commands);
  }

  getCommands(): Command[] {
    return this.commands();
  }

  addChatMessage(message: ChatMessage): void {
    this.chatMessages.update((msgs) => [...msgs, message]);
  }

  setChatMessages(messages: ChatMessage[]): void {
    this.chatMessages.set(messages);
  }

  getChatMessages(): ChatMessage[] {
    return this.chatMessages();
  }

  setWindowInfo(info: WindowInfo[]): void {
    this.windowInfo.set(info);
  }

  getWindowInfo(): WindowInfo[] {
    return this.windowInfo();
  }

  setSettingsLoaded(loaded: boolean): void {
    this.settingsLoaded.set(loaded);
  }

  isSettingsLoaded(): boolean {
    return this.settingsLoaded();
  }

  setCommandsLoaded(loaded: boolean): void {
    this.commandsLoaded.set(loaded);
  }

  isCommandsLoaded(): boolean {
    return this.commandsLoaded();
  }

  clearAll(): void {
    this.settings.set(null);
    this.commands.set([]);
    this.chatMessages.set([]);
    this.windowInfo.set([]);
    this.settingsLoaded.set(false);
    this.commandsLoaded.set(false);
  }
}
