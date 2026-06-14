import { Injectable, signal, computed, inject } from "@angular/core";
import { Command } from "@models/command.model";
import { LoggingService } from "@services/logging.service";
import { getLoggingService } from "@tauri-apps/logger";

export interface CommandState {
  commands: Command[];
  loaded: boolean;
  loading: boolean;
}

const initialCommandState: CommandState = {
  commands: [],
  loaded: false,
  loading: false,
};

@Injectable({ providedIn: "root" })
export class CommandStore {
  private logger = getLoggingService();

  private readonly _state = signal<CommandState>(initialCommandState);

  readonly state = this._state.asReadonly();
  readonly commands = computed(() => this._state().commands);
  readonly loaded = computed(() => this._state().loaded);
  readonly loading = computed(() => this._state().loading);

  readonly commandCount = computed(() => this._state().commands.length);

  readonly enabledCommands = computed(() => this._state().commands.filter((cmd) => cmd.enabled));

  readonly programmaticCommands = computed(() =>
    this._state().commands.filter((cmd) => cmd.is_programmatic)
  );

  readonly regularCommands = computed(() =>
    this._state().commands.filter((cmd) => !cmd.is_programmatic)
  );

  setCommands(commands: Command[]): void {
    this._state.update((current) => ({
      ...current,
      commands,
      loaded: true,
      loading: false,
    }));
  }

  addCommand(command: Command): void {
    this._state.update((current) => ({
      ...current,
      commands: [command, ...current.commands],
    }));
  }

  updateCommand(updatedCommand: Command): void {
    this._state.update((current) => ({
      ...current,
      commands: current.commands.map((cmd) =>
        cmd.id === updatedCommand.id ? updatedCommand : cmd
      ),
    }));
  }

  removeCommand(commandId: string): void {
    this._state.update((current) => ({
      ...current,
      commands: current.commands.filter((cmd) => cmd.id !== commandId),
    }));
  }

  setLoading(loading: boolean): void {
    this._state.update((current) => ({ ...current, loading }));
  }

  reset(): void {
    this._state.set(initialCommandState);
  }

  getCommandById(id: string): Command | undefined {
    return this._state().commands.find((cmd) => cmd.id === id);
  }
}
