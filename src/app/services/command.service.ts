/* sys lib */
import { Injectable, inject } from "@angular/core";
import { getAppLogger } from "@services/logging.service";
import { Command, CommandTemplateExtended, PlatformInfo } from "@models/command.model";
import { v4 as uuidv4 } from "uuid";

/* services */
import { UnifiedStorageService } from "@core/services/unified-storage.service";
import { TauriApiService } from "@app/api/tauri-api.service";

export class CommandError extends Error {
  constructor(
    message: string,
    public code?: string
  ) {
    super(message);
    this.name = "CommandError";
  }
}

@Injectable({
  providedIn: "root",
})
export class CommandService {
  private isLoaded = false;
  private logger = getAppLogger();
  private tauriApi = inject(TauriApiService);

  constructor(private unifiedStorage: UnifiedStorageService) {}

  async getCommands(): Promise<Command[]> {
    if (!this.isLoaded) {
      await this.loadCommands();
    }
    return this.unifiedStorage.commands();
  }

  getCommandsSignal() {
    return this.unifiedStorage.commands;
  }

  private async loadCommands(): Promise<void> {
    try {
      await this.unifiedStorage.loadCommands();
      this.isLoaded = true;
    } catch (error) {
      this.logger.error("Failed to load commands", error, { context: "CommandService" });
      throw new CommandError(`Error loading commands: ${error}`, "LOAD_ERROR");
    }
  }

  private async saveCommands(commands: Command[]): Promise<void> {
    try {
      await this.unifiedStorage.saveCommands(commands);
    } catch (error) {
      this.logger.error("Error saving commands:", error, { context: "CommandService" });
      throw new CommandError(`Error saving commands: ${error}`, "SAVE_ERROR");
    }
  }

  async saveCommandsOrder(commands: Command[]): Promise<void> {
    await this.saveCommands(commands);
  }

  async addCommand(command: Omit<Command, "id">): Promise<Command> {
    const currentCommands = this.unifiedStorage.commands();
    const newCommand: Command = {
      ...command,
      id: uuidv4(),
      name: command.name.trim(),
      trigger_phrases: command.trigger_phrases.map((tp) => ({
        ...tp,
        phrase: tp.phrase.trim().toLowerCase(),
      })),
    };

    const updatedCommands = [...currentCommands, newCommand];

    try {
      await this.saveCommands(updatedCommands);
      return newCommand;
    } catch (error) {
      throw error;
    }
  }

  async updateCommand(updatedCommand: Command): Promise<void> {
    const currentCommands = this.unifiedStorage.commands();
    const index = currentCommands.findIndex((cmd: Command) => cmd.id === updatedCommand.id);

    if (index === -1) {
      throw new CommandError("Command not found", "NOT_FOUND");
    }

    const sanitizedCommand: Command = {
      ...updatedCommand,
      name: updatedCommand.name.trim(),
      trigger_phrases: updatedCommand.trigger_phrases.map((tp) => ({
        ...tp,
        phrase: tp.phrase.trim().toLowerCase(),
      })),
    };

    const updatedCommands = [...currentCommands];
    updatedCommands[index] = sanitizedCommand;

    try {
      await this.saveCommands(updatedCommands);
    } catch (error) {
      throw error;
    }
  }

  async deleteCommand(id: string): Promise<void> {
    const currentCommands = this.unifiedStorage.commands();
    const commandToDelete = currentCommands.find((cmd: Command) => cmd.id === id);

    if (!commandToDelete) {
      throw new CommandError("Command not found", "NOT_FOUND");
    }

    if (commandToDelete.is_programmatic) {
      throw new CommandError("Cannot delete programmable commands", "PROGRAMMATIC_DELETE");
    }

    const filteredCommands = currentCommands.filter((cmd: Command) => cmd.id !== id);

    try {
      await this.saveCommands(filteredCommands);
    } catch (error) {
      throw error;
    }
  }

  async refreshCommands(): Promise<void> {
    this.isLoaded = false;
    await this.loadCommands();
  }

  async getPlatform(): Promise<PlatformInfo> {
    try {
      return await this.tauriApi.invoke<PlatformInfo>("get_current_platform");
    } catch (error) {
      this.logger.error("Failed to get platform", error, { context: "CommandService" });
      throw new CommandError(`Error getting platform: ${error}`, "PLATFORM_ERROR");
    }
  }

  async getCommandTemplates(): Promise<CommandTemplateExtended[]> {
    try {
      return await this.tauriApi.invoke<CommandTemplateExtended[]>("get_command_templates");
    } catch (error) {
      this.logger.error("Failed to get command templates", error, { context: "CommandService" });
      throw new CommandError(`Error getting command templates: ${error}`, "TEMPLATES_ERROR");
    }
  }
}
