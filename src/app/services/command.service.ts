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
    const response: Response = await invoke("loadCommands");
    if (response.status === "success") {
      const commandsJson = response.data as string;
      let commands: any[] = commandsJson ? JSON.parse(commandsJson) : [];

      commands.forEach((cmd, index) => {
        if (cmd.position === undefined) {
          cmd.position = index;
        }
      });

      commands.sort((a: Command, b: Command) => a.position - b.position);
      return commands;
    } else {
      throw new Error(`Failed to load commands: ${response.message}`);
    }
  }

  async saveCommands(commands: Command[]): Promise<Response> {
    try {
      const commandsJson = JSON.stringify(commands);
      const response: Response = await invoke("saveCommands", { commands: commandsJson });
      if (response.status === "success") {
      } else {
        console.error("Failed to save commands to backend:", response.message);
      }
      return response;
    } catch (error) {
      console.error("Error invoking save_commands:", error);
      return { status: "error", message: `Error saving commands: ${error}`, data: "" };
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
