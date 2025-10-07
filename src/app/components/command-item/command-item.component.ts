/* sys lib */
import { Component, EventEmitter, Input, Output } from "@angular/core";
import { CommonModule } from "@angular/common";

/* materials */
import { DragDropModule } from "@angular/cdk/drag-drop";
import { MatIconModule } from "@angular/material/icon";

/* models */
import { Command } from "@models/command.model";

@Component({
  selector: "app-command-item",
  standalone: true,
  imports: [CommonModule, DragDropModule, MatIconModule],
  templateUrl: "./command-item.component.html",
})
export class CommandItemComponent {
  @Input() command: Command = {
    id: "",
    name: "",
    triggerPhrase: "",
    target: "",
    commandType: "open",
    position: 0,
  };

  @Output() edit = new EventEmitter<Command>();
  @Output() delete = new EventEmitter<string>();
}
