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
        const sortedCommands: Command[] = commands;
        return sortedCommands;
      } else {
        console.error("Failed to load commands from backend:", response.message);
        return [];
      }
    } catch (error) {
      console.error("Error invoking load_commands:", error);
      return [];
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

  async addCommand(command: Omit<Command, "id">): Promise<Command | null> {
    const commands = await this.getCommands();
    const newCommand: Command = { ...command, id: uuidv4() };
    commands.push(newCommand);
    const response = await this.saveCommands(commands);
    if (response.status === "success") {
      return newCommand;
    } else {
      return null;
    }
  }

  async updateCommand(updatedCommand: Command): Promise<boolean> {
    let commands = await this.getCommands();
    const index = commands.findIndex((cmd) => cmd.id === updatedCommand.id);
    if (index !== -1) {
      commands[index] = updatedCommand;
      const response = await this.saveCommands(commands);
      return response.status === "success";
    }
    return false;
  }

  async deleteCommand(id: string): Promise<boolean> {
    let commands = await this.getCommands();
    const initialLength = commands.length;
    commands = commands.filter((cmd) => cmd.id !== id);
    const response = await this.saveCommands(commands);
    return response.status === "success" && commands.length < initialLength;
  }
}
