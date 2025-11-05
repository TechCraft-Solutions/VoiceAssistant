/* sys lib */
import { Injectable } from "@angular/core";
import { BehaviorSubject, Observable, throwError } from "rxjs";
import { Command } from "@models/command.model";
import { v4 as uuidv4 } from "uuid";
import { invoke } from "@tauri-apps/api/core";

/* models */
import { Response } from "@models/response.model";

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
  private commandsSubject = new BehaviorSubject<Command[]>([]);
  public commands$ = this.commandsSubject.asObservable();

  private isLoaded = false;

  constructor() {}

  async getCommands(): Promise<Command[]> {
    if (!this.isLoaded) {
      await this.loadCommands();
    }
    return this.commandsSubject.value;
  }

  getCommandsObservable(): Observable<Command[]> {
    return this.commands$;
  }

  private async loadCommands(): Promise<void> {
    try {
      const response: Response<Command[]> = await invoke("loadCommands");
      if (response.status === "success") {
        this.commandsSubject.next(response.data);
        this.isLoaded = true;
      } else {
        console.error(`Failed to load commands: ${response.message}`);
        this.commandsSubject.next([]);
        throw new CommandError(`Failed to load commands: ${response.message}`, "LOAD_FAILED");
      }
    } catch (error) {
      console.error("Error loading commands:", error);
      this.commandsSubject.next([]);
      throw new CommandError(`Error loading commands: ${error}`, "LOAD_ERROR");
    }
  }

  private async saveCommands(commands: Command[]): Promise<void> {
    try {
      const response: Response<void> = await invoke("saveCommands", { commands });
      if (response.status !== "success") {
        throw new CommandError(response.message, "SAVE_FAILED");
      }
      this.commandsSubject.next(commands);
    } catch (error) {
      console.error("Error saving commands:", error);
      throw new CommandError(`Error saving commands: ${error}`, "SAVE_ERROR");
    }
  }

  private validateCommand(command: Partial<Command>): void {
    if (!command.name?.trim()) {
      throw new CommandError("Command name is required", "VALIDATION_ERROR");
    }
    if (!command.triggerPhrases?.length) {
      throw new CommandError("At least one trigger phrase is required", "VALIDATION_ERROR");
    }
    if (command.triggerPhrases.some((tp) => !tp.phrase?.trim())) {
      throw new CommandError("All trigger phrases must be non-empty", "VALIDATION_ERROR");
    }
  }

  async addCommand(command: Omit<Command, "id">): Promise<Command> {
    this.validateCommand(command);

    const currentCommands = this.commandsSubject.value;
    const newCommand: Command = {
      ...command,
      id: uuidv4(),
      name: command.name.trim(),
      triggerPhrases: command.triggerPhrases.map((tp) => ({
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
    this.validateCommand(updatedCommand);

    const currentCommands = this.commandsSubject.value;
    const index = currentCommands.findIndex((cmd) => cmd.id === updatedCommand.id);

    if (index === -1) {
      throw new CommandError("Command not found", "NOT_FOUND");
    }

    const sanitizedCommand: Command = {
      ...updatedCommand,
      name: updatedCommand.name.trim(),
      triggerPhrases: updatedCommand.triggerPhrases.map((tp) => ({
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
    const currentCommands = this.commandsSubject.value;
    const commandToDelete = currentCommands.find((cmd) => cmd.id === id);

    if (!commandToDelete) {
      throw new CommandError("Command not found", "NOT_FOUND");
    }

    if (commandToDelete.isProgrammatic) {
      throw new CommandError("Cannot delete programmable commands", "PROGRAMMATIC_DELETE");
    }

    const filteredCommands = currentCommands.filter((cmd) => cmd.id !== id);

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

  getCommandById(id: string): Command | undefined {
    return this.commandsSubject.value.find((cmd) => cmd.id === id);
  }

  searchCommands(query: string): Command[] {
    const commands = this.commandsSubject.value;
    const lowerQuery = query.toLowerCase();
    return commands.filter(
      (cmd) =>
        cmd.name.toLowerCase().includes(lowerQuery) ||
        cmd.triggerPhrases.some((tp) => tp.phrase.includes(lowerQuery))
    );
  }
}
