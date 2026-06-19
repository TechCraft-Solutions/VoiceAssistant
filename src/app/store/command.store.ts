import { Injectable, signal, computed } from "@angular/core";
import { Command } from "@entities/command.model";

export interface CommandState {
  commands: Command[];
}

@Injectable({ providedIn: "root" })
export class CommandStore {
  private _commands = signal<Command[]>([]);

  commands = computed(() => this._commands());

  state = computed<CommandState>(() => ({ commands: this._commands() }));

  setCommands(commands: Command[]): void {
    this._commands.set(commands);
  }

  getCommandById(id: string): Command | undefined {
    return this._commands().find((c) => c.id === id);
  }

  updateCommand(updated: Command): void {
    this._commands.update((cmds) => cmds.map((c) => (c.id === updated.id ? updated : c)));
  }

  addCommand(command: Command): void {
    this._commands.update((cmds) => [...cmds, command]);
  }

  removeCommand(id: string): void {
    this._commands.update((cmds) => cmds.filter((c) => c.id !== id));
  }
}
