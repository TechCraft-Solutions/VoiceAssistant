/* sys lib */
import { Component, EventEmitter, Input, Output } from "@angular/core";
import { CommonModule } from "@angular/common";

/* materials */
import { DragDropModule } from "@angular/cdk/drag-drop";
import { MatIconModule } from "@angular/material/icon";

/* models */
import { Command, Language } from "@models/command.model";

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
    triggerPhrases: [],
    target: "",
    commandType: "open",
  };
  @Input() selectedLanguage!: Language;

  @Output() edit = new EventEmitter<Command>();
  @Output() delete = new EventEmitter<string>();

  getPhrase(): string {
    return (
      this.command.triggerPhrases.find((p) => p.language === this.selectedLanguage)?.phrase || ""
    );
  }
}
