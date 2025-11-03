/* sys lib */
import { Injectable } from "@angular/core";
import { Command } from "@models/command.model";
import { v4 as uuidv4 } from "uuid";
import { invoke } from "@tauri-apps/api/core";

/* models */
import { Response } from "@models/response.model";

@Injectable({
  providedIn: "root",
})
export class CommandService {
  constructor() {}

  async getCommands(): Promise<Command[]> {
    try {
      const response: Response<Command[]> = await invoke("loadCommands");
      if (response.status === "success") {
        return response.data;
      } else {
        console.error(`Failed to load commands: ${response.message}`);
        return [];
      }
    } catch (error) {
      console.error("Error loading commands:", error);
      return [];
    }
  }

  async saveCommands(commands: Command[]): Promise<Response<void>> {
    try {
      const response: Response<void> = await invoke("saveCommands", { commands });
      if (response.status !== "success") {
        console.error(response.message);
      }
      return response;
    } catch (error) {
      console.error("Error invoking save_commands:", error);
      return { status: "error", message: `Error saving commands: ${error}`, data: undefined };
    }
  }

  async addCommand(command: Omit<Command, "id">): Promise<Command> {
    const commands = await this.getCommands();
    const newCommand: Command = { ...command, id: uuidv4() };
    commands.push(newCommand);
    const response = await this.saveCommands(commands);
    if (response.status === "success") {
      return newCommand;
    } else {
      throw new Error("Failed to add command");
    }
  }

  async updateCommand(updatedCommand: Command): Promise<void> {
    const commands = await this.getCommands();
    const index = commands.findIndex((cmd) => cmd.id === updatedCommand.id);
    if (index !== -1) {
      commands[index] = updatedCommand;
      const response = await this.saveCommands(commands);
      if (response.status !== "success") {
        throw new Error("Failed to update command");
      }
    } else {
      throw new Error("Command not found");
    }
  }

  async deleteCommand(id: string): Promise<void> {
    const commands = await this.getCommands();
    const commandToDelete = commands.find((cmd) => cmd.id === id);

    if (commandToDelete?.isProgrammatic) {
      throw new Error("Cannot delete programmable commands");
    }

    const filteredCommands = commands.filter((cmd) => cmd.id !== id);
    if (filteredCommands.length !== commands.length) {
      const response = await this.saveCommands(filteredCommands);
      if (response.status !== "success") {
        throw new Error("Failed to delete command");
      }
    } else {
      throw new Error("Command not found");
    }
  }
}
