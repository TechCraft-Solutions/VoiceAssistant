import { Injectable, inject } from "@angular/core";
import { Observable, from, of, throwError } from "rxjs";
import { catchError, tap, map } from "rxjs/operators";
import { invoke } from "@tauri-apps/api/core";
import { SettingsStore } from "@stores/settings.store";
import { CommandStore } from "@stores/command.store";
import { Command } from "@models/command.model";
import { SettingsModel } from "@models/generated/settings.model";
import { LoggingService } from "@services/logging.service";
import { SettingsResponse, CommandsResponse } from "@models/api.models";

@Injectable({ providedIn: "root" })
export class ApiService {
  private logger = inject(LoggingService);
  private settingsStore = inject(SettingsStore);
  private commandStore = inject(CommandStore);

  async invokeCommand<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
    this.logger.debug(`API: Invoking ${cmd}`, "ApiService", args);
    try {
      const result = await invoke<T>(cmd, args);
      return result;
    } catch (error) {
      this.logger.error(`API: ${cmd} failed`, "ApiService", { error });
      throw error;
    }
  }

  async get<T>(route: string, args?: Record<string, unknown>): Promise<T> {
    return this.invokeCommand<T>(route, args);
  }

  async post<T>(route: string, args?: Record<string, unknown>): Promise<T> {
    return this.invokeCommand<T>(route, args);
  }

  async loadSettings(): Promise<SettingsModel> {
    const response = await this.invokeCommand<SettingsResponse>("load_settings");
    if (response.status === "success") {
      this.settingsStore.setSettings(response.data);
      return response.data;
    }
    throw new Error(response.message || "Failed to load settings");
  }

  async saveSettings(settings: SettingsModel): Promise<void> {
    const previousState = this.settingsStore.state();
    this.settingsStore.updateSettings(settings);

    try {
      const response = await this.invokeCommand<{ status: string; message?: string }>(
        "save_settings",
        { settings }
      );
      if (response.status !== "success") {
        this.settingsStore.setSettings(previousState);
        throw new Error(response.message);
      }
    } catch (error) {
      this.settingsStore.setSettings(previousState);
      throw error;
    }
  }

  async loadCommands(): Promise<Command[]> {
    const response = await this.invokeCommand<CommandsResponse>("load_commands");
    if (response.status === "success") {
      this.commandStore.setCommands(response.data);
      return response.data;
    }
    throw new Error(response.message || "Failed to load commands");
  }

  async saveCommands(commands: Command[]): Promise<void> {
    const previousState = this.commandStore.state();
    this.commandStore.setCommands(commands);

    try {
      const response = await this.invokeCommand<{ status: string; message?: string }>(
        "save_commands",
        { commands }
      );
      if (response.status !== "success") {
        this.commandStore.setCommands(previousState.commands);
        throw new Error(response.message);
      }
    } catch (error) {
      this.commandStore.setCommands(previousState.commands);
      throw error;
    }
  }

  async addCommand(command: Omit<Command, "id">): Promise<Command> {
    const newCommand: Command = {
      ...command,
      id: this.generateId(),
      name: command.name.trim(),
      trigger_phrases: command.trigger_phrases.map((tp) => ({
        ...tp,
        phrase: tp.phrase.trim().toLowerCase(),
      })),
    };

    const currentCommands = this.commandStore.commands();
    this.commandStore.addCommand(newCommand);

    try {
      await this.saveCommands([...currentCommands, newCommand]);
      return newCommand;
    } catch (error) {
      this.commandStore.removeCommand(newCommand.id);
      throw error;
    }
  }

  async updateCommand(updatedCommand: Command): Promise<void> {
    const previousCommand = this.commandStore.getCommandById(updatedCommand.id);
    this.commandStore.updateCommand(updatedCommand);

    try {
      const currentCommands = this.commandStore.commands();
      await this.saveCommands(currentCommands);
    } catch (error) {
      if (previousCommand) {
        this.commandStore.updateCommand(previousCommand);
      }
      throw error;
    }
  }

  async deleteCommand(id: string): Promise<void> {
    const previousCommands = this.commandStore.state();
    this.commandStore.removeCommand(id);

    try {
      const remainingCommands = this.commandStore.commands();
      await this.saveCommands(remainingCommands);
    } catch (error) {
      this.commandStore.setCommands(previousCommands.commands);
      throw error;
    }
  }

  private generateId(): string {
    return `cmd_${Date.now()}_${Math.random().toString(36).substring(2, 9)}`;
  }
}
