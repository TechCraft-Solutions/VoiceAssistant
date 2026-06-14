/* sys lib */
import {
  Component,
  OnInit,
  OnDestroy,
  HostListener,
  effect,
  ChangeDetectionStrategy,
  ChangeDetectorRef,
  inject,
} from "@angular/core";
import { CommonModule } from "@angular/common";
import { FormsModule, ReactiveFormsModule } from "@angular/forms";
import { DragDropModule, CdkDragDrop, moveItemInArray } from "@angular/cdk/drag-drop";

/* materials */
import { MatIconModule } from "@angular/material/icon";
import { MatDialog } from "@angular/material/dialog";

/* components */
import { ManageCommandComponent } from "@components/manage-command/manage-command.component";
import { CommandListComponent } from "@components/command-list/command-list.component";
import {
  ConfirmDialogComponent,
  ConfirmDialogData,
} from "@components/confirm-dialog/confirm-dialog.component";
import { ButtonComponent } from "@components/ui/button/button.component";

/* services */
import { CommandService, CommandError } from "@services/command.service";
import { SettingsService } from "@services/settings.service";
import { LoggingService } from "@services/logging.service";
import { getLoggingService } from "@tauri-apps/logger";

/* models */
import { Command, CommandTemplateExtended, Language, PlatformInfo } from "@models/command.model";

@Component({
  selector: "app-command-view",
  standalone: true,
  imports: [
    CommonModule,
    FormsModule,
    ReactiveFormsModule,
    DragDropModule,
    MatIconModule,
    ManageCommandComponent,
    CommandListComponent,
    ConfirmDialogComponent,
    ButtonComponent,
  ],
  templateUrl: "./command.view.html",
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class CommandView implements OnInit, OnDestroy {
  commands: Command[] = [];
  filteredCommands: Command[] = [];
  currentCommand: Command | Omit<Command, "id"> = {
    name: "",
    trigger_phrases: [],
    target: "",
    command_type: "open",
    is_programmatic: false,
    enabled: true,
  };
  isEditing: boolean = false;
  editingProgrammatic: boolean = false;
  showCommandModal: boolean = false;
  selectedLanguage: Language = "English";
  isLoading: boolean = false;
  errorMessage: string = "";
  selectedCommandIds: string[] = [];
  templates: CommandTemplateExtended[] = [];
  platform: PlatformInfo = { os: "linux", is_mobile: false };

  private commandsEffect: ReturnType<typeof effect> | null = null;
  private logger = getLoggingService();

  constructor(
    private commandService: CommandService,
    private settingsService: SettingsService,
    private cdr: ChangeDetectorRef,
    private dialog: MatDialog
  ) {
    this.commandsEffect = effect(() => {
      const commands = this.commandService.getCommandsSignal()();
      this.commands = commands;
      this.filteredCommands = commands;
      this.isLoading = false;
      this.cdr.markForCheck();
    });
  }

  async ngOnInit(): Promise<void> {
    try {
      const settings = await this.settingsService.loadSettings();
      this.selectedLanguage = settings.selected_voice_language as Language;
    } catch (e) {
      this.logger.error("Failed to load settings", e, { context: "CommandView" });
    }

    try {
      this.templates = await this.commandService.getCommandTemplates();
      this.platform = await this.commandService.getPlatform();
    } catch (e) {
      this.logger.error("Failed to load templates or platform", e, { context: "CommandView" });
    }

    await this.loadCommands();
    this.filteredCommands = this.commands;
  }

  ngOnDestroy(): void {
    this.commandsEffect?.destroy();
  }

  async loadCommands(): Promise<void> {
    this.isLoading = true;
    this.errorMessage = "";
    try {
      await this.commandService.getCommands();
    } catch (error) {
      this.logger.error("Error loading commands in UI:", error, { context: "CommandView" });
      this.errorMessage = error instanceof CommandError ? error.message : "Failed to load commands";
      this.commands = [];
    } finally {
      this.isLoading = false;
    }
  }

  async onSaveCommand(command: Command | Omit<Command, "id">): Promise<void> {
    try {
      if (this.isEditing) {
        await this.commandService.updateCommand(command as Command);
      } else {
        await this.commandService.addCommand(command);
      }
      this.closeCommandModal();
    } catch (error) {
      this.logger.error("Error saving command:", error, { context: "CommandView" });
      this.errorMessage = error instanceof CommandError ? error.message : "Failed to save command";
    }
  }

  editCommand(command: Command): void {
    this.currentCommand = { ...command };
    this.isEditing = true;
    this.editingProgrammatic = command.is_programmatic || false;
    this.showCommandModal = true;
  }

  async deleteCommand(id: string): Promise<void> {
    const dialogRef = this.dialog.open(ConfirmDialogComponent, {
      data: { message: "Are you sure you want to delete this command?" },
      backdropClass: "bg-black/50",
    });

    const confirmed = await dialogRef.afterClosed().toPromise();
    if (confirmed) {
      try {
        await this.commandService.deleteCommand(id);
      } catch (error) {
        this.logger.error("Error deleting command:", error, { context: "CommandView" });
        this.errorMessage =
          error instanceof CommandError ? error.message : "Failed to delete command";
      }
    }
  }

  async toggleCommandEnabled(event: { id: string; enabled: boolean }): Promise<void> {
    try {
      const command = this.commands.find((c) => c.id === event.id);
      if (command) {
        const updatedCommand = { ...command, enabled: event.enabled };
        await this.commandService.updateCommand(updatedCommand);
      }
    } catch (error) {
      this.logger.error("Error toggling command enabled status:", error, { context: "CommandView" });
      this.errorMessage =
        error instanceof CommandError ? error.message : "Failed to update command";
    }
  }

  async drop(event: CdkDragDrop<Command[]>): Promise<void> {
    const draggedCommand = this.commands[event.previousIndex];
    const isDraggedSelected = this.selectedCommandIds.includes(draggedCommand.id);

    if (isDraggedSelected && this.selectedCommandIds.length > 1) {
      const selectedIndices = this.commands
        .map((cmd, index) => ({ cmd, index }))
        .filter(({ cmd }) => this.selectedCommandIds.includes(cmd.id))
        .map(({ index }) => index)
        .sort((a, b) => a - b);

      const draggedPositionInSelection = selectedIndices.indexOf(event.previousIndex);

      const newStartIndex = event.currentIndex - draggedPositionInSelection;

      const clampedStartIndex = Math.max(
        0,
        Math.min(newStartIndex, this.commands.length - selectedIndices.length)
      );

      const selectedCommands = [];
      for (let i = selectedIndices.length - 1; i >= 0; i--) {
        selectedCommands.unshift(this.commands.splice(selectedIndices[i], 1)[0]);
      }

      for (let i = 0; i < selectedCommands.length; i++) {
        this.commands.splice(clampedStartIndex + i, 0, selectedCommands[i]);
      }
    } else {
      moveItemInArray(this.commands, event.previousIndex, event.currentIndex);
    }

    await this.updateCommandOrder();
  }

  private async updateCommandOrder(): Promise<void> {
    try {
      await this.commandService.saveCommandsOrder(this.commands);
    } catch (error) {
      this.logger.error("Error updating command order:", error, { context: "CommandView" });
      this.errorMessage =
        error instanceof CommandError ? error.message : "Failed to update command order";
    }
  }

  openCommandModal(): void {
    this.isEditing = false;
    this.currentCommand = {
      name: "",
      trigger_phrases: [],
      target: "",
      command_type: "open",
      is_programmatic: false,
      enabled: true,
    };
    this.showCommandModal = true;
  }

  closeCommandModal(): void {
    this.showCommandModal = false;
    this.resetForm();
  }

  resetForm(): void {
    this.currentCommand = {
      name: "",
      trigger_phrases: [],
      target: "",
      command_type: "open",
      is_programmatic: false,
      enabled: true,
    };
    this.isEditing = false;
    this.editingProgrammatic = false;
  }

  resetFormAndCloseModal(): void {
    this.resetForm();
    this.closeCommandModal();
  }

  async refreshCommands(): Promise<void> {
    await this.commandService.refreshCommands();
  }

  getProgrammaticCount(): number {
    return this.commands.filter((c) => c.is_programmatic).length;
  }

  getTotalTriggerPhrases(): number {
    return this.commands.reduce((sum, cmd) => sum + cmd.trigger_phrases.length, 0);
  }

  getFilteredProgrammaticCount(): number {
    return this.filteredCommands.filter((c) => c.is_programmatic).length;
  }

  onSelectionChanged(selectedIds: string[]): void {
    this.selectedCommandIds = selectedIds;
  }

  async toggleSelectedCommands(): Promise<void> {
    if (this.selectedCommandIds.length === 0) return;

    try {
      const selectedCommands = this.commands.filter((c) => this.selectedCommandIds.includes(c.id));
      const allEnabled = selectedCommands.every((c) => c.enabled ?? true);
      const newEnabledState = !allEnabled;

      for (const command of selectedCommands) {
        const updatedCommand = { ...command, enabled: newEnabledState };
        await this.commandService.updateCommand(updatedCommand);
      }
    } catch (error) {
      this.logger.error("Error toggling selected commands:", error, { context: "CommandView" });
      this.errorMessage =
        error instanceof CommandError ? error.message : "Failed to update commands";
    }
  }

  getToggleButtonText(): string {
    if (this.selectedCommandIds.length === 0) return "";

    const selectedCommands = this.commands.filter((c) => this.selectedCommandIds.includes(c.id));
    const allEnabled = selectedCommands.every((c) => c.enabled ?? true);

    return allEnabled ? "Disable" : "Enable";
  }

  clearSelection(): void {
    this.selectedCommandIds = [];

    this.onSelectionChanged([]);
  }

  @HostListener("document:keydown.escape", ["$event"])
  onEscapeKey(event: Event): void {
    const keyboardEvent = event as KeyboardEvent;
    if (this.selectedCommandIds.length > 0) {
      this.clearSelection();
    }
  }

  searchCommands(query: string): void {
    if (!query.trim()) {
      this.filteredCommands = this.commands;
      return;
    }

    const lowerQuery = query.toLowerCase();
    this.filteredCommands = this.commands.filter(
      (command) =>
        command.name.toLowerCase().includes(lowerQuery) ||
        command.trigger_phrases.some((phrase) => phrase.phrase.toLowerCase().includes(lowerQuery))
    );
  }
}
