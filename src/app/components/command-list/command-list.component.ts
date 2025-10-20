/* sys lib */
import { Component, EventEmitter, Input, Output } from "@angular/core";
import { CommonModule } from "@angular/common";
import { DragDropModule, CdkDragDrop } from "@angular/cdk/drag-drop";

/* materials */
import { MatIconModule } from "@angular/material/icon";

/* models */
import { Command, Language } from "@models/command.model";

/* components */
import { CommandItemComponent } from "@components/command-item/command-item.component";

@Component({
  selector: "app-command-list",
  standalone: true,
  imports: [CommonModule, DragDropModule, MatIconModule, CommandItemComponent],
  templateUrl: "./command-list.component.html",
})
export class CommandListComponent {
  @Input() commands: Command[] = [];
  @Input() selectedLanguage: Language = "English";
  @Output() edit = new EventEmitter<Command>();
  @Output() delete = new EventEmitter<string>();
  @Output() dropped = new EventEmitter<CdkDragDrop<Command[]>>();

  onEdit(command: Command): void {
    this.edit.emit(command);
  }

  onDelete(id: string): void {
    this.delete.emit(id);
  }

  onDrop(event: CdkDragDrop<Command[]>): void {
    this.dropped.emit(event);
  }
}
