/* sys lib */
import { Component, OnInit } from "@angular/core";
import { CommonModule } from "@angular/common";
import { FormsModule, ReactiveFormsModule } from "@angular/forms";
import { DragDropModule, CdkDragDrop, moveItemInArray } from "@angular/cdk/drag-drop";

/* angular material */
import { MatIconModule } from "@angular/material/icon";

/* components */
import { ManageCommandComponent } from "@components/manage-command/manage-command.component";
import { CommandListComponent } from "@components/command-list/command-list.component";

/* services */
import { CommandService } from "@services/command.service";
import { SettingsService } from "@services/settings.service";

/* models */
import { Command, Language } from "@models/command.model";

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
  ],
  templateUrl: "./command.view.html",
})
export class CommandView implements OnInit {
  commands: Command[] = [];
  currentCommand: Command | Omit<Command, "id"> = {
    name: "",
    triggerPhrases: [],
    target: "",
    commandType: "open",
    isProgrammatic: false,
  };
  isEditing: boolean = false;
  showCommandModal: boolean = false;
  selectedLanguage: Language = "English";

  constructor(
    private commandService: CommandService,
    private settingsService: SettingsService
  ) {}

  async ngOnInit(): Promise<void> {
    try {
      const settings = await this.settingsService.loadSettings();
      this.selectedLanguage = settings.selectedVoiceLanguage as Language;
    } catch (e) {
      console.error("Failed to load settings", e);
    }
    await this.loadCommands();
  }

  async loadCommands(): Promise<void> {
    try {
      this.commands = await this.commandService.getCommands();
    } catch (error) {
      console.error("Error loading commands in UI:", error);
      this.commands = [];
    }
  }

  async onSaveCommand(command: Command | Omit<Command, "id">): Promise<void> {
    if (this.isEditing) {
      await this.commandService.updateCommand(command as Command);
    } else {
      await this.commandService.addCommand(command);
    }
    this.closeCommandModal();
    await this.loadCommands();
  }

  editCommand(command: Command): void {
    this.currentCommand = { ...command };
    this.isEditing = true;
    this.showCommandModal = true;
  }

  async deleteCommand(id: string): Promise<void> {
    if (confirm("Are you sure you want to delete this command?")) {
      await this.commandService.deleteCommand(id);
      await this.loadCommands();
    }
  }

  drop(event: CdkDragDrop<Command[]>): void {
    moveItemInArray(this.commands, event.previousIndex, event.currentIndex);
  }

  openCommandModal(): void {
    this.isEditing = false;
    this.currentCommand = {
      name: "",
      triggerPhrases: [],
      target: "",
      commandType: "open",
      isProgrammatic: false,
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
      triggerPhrases: [],
      target: "",
      commandType: "open",
      isProgrammatic: false,
    };
    this.isEditing = false;
  }

  resetFormAndCloseModal(): void {
    this.resetForm();
    this.closeCommandModal();
  }
}
