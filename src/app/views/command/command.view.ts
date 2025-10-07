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

/* models */
import { Command } from "@models/command.model";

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
    triggerPhrase: "",
    target: "",
    commandType: "open",
    position: 0,
  };
  isEditing: boolean = false;
  showCommandModal: boolean = false;

  constructor(private commandService: CommandService) {}

  ngOnInit(): void {
    this.loadCommands();
  }

  async loadCommands(): Promise<void> {
    this.commands = await this.commandService.getCommands();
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
    this.saveCommandOrder();
  }

  async saveCommandOrder(): Promise<void> {
    this.commands.forEach((cmd, index) => {
      cmd.position = index;
    });
    await this.commandService.saveCommands(this.commands);
  }

  openCommandModal(): void {
    this.isEditing = false;
    this.currentCommand = {
      name: "",
      triggerPhrase: "",
      target: "",
      commandType: "open",
      position: this.commands.length,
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
      triggerPhrase: "",
      target: "",
      commandType: "open",
      position: 0,
    };
    this.isEditing = false;
  }

  resetFormAndCloseModal(): void {
    this.resetForm();
    this.closeCommandModal();
  }
}
