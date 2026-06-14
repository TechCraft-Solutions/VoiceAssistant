/* sys lib */
import {
  Component,
  EventEmitter,
  Input,
  Output,
  ChangeDetectionStrategy,
  inject,
} from "@angular/core";
import { CommonModule } from "@angular/common";

/* materials */
import { DragDropModule } from "@angular/cdk/drag-drop";
import { MatIconModule } from "@angular/material/icon";
import { MatSlideToggleModule } from "@angular/material/slide-toggle";

/* models */
import { Command, Language } from "@models/command.model";
import { LoggingService } from "@services/logging.service";
import { getLoggingService } from "@tauri-apps/logger";

@Component({
  selector: "app-command-item",
  standalone: true,
  imports: [CommonModule, DragDropModule, MatIconModule, MatSlideToggleModule],
  templateUrl: "./command-item.component.html",
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class CommandItemComponent {
  private logger = getLoggingService();

  @Input() command: Command = {
    id: "",
    name: "",
    trigger_phrases: [],
    target: "",
    command_type: "open",
    is_programmatic: false,
    enabled: true,
  };
  @Input() selectedLanguage!: Language;
  @Input() selected: boolean = false;

  @Output() edit = new EventEmitter<Command>();
  @Output() delete = new EventEmitter<string>();
  @Output() toggleEnabled = new EventEmitter<{ id: string; enabled: boolean }>();

  constructor() {
    this.logger.debug("CommandItemComponent: Initialized", { context: "CommandItemComponent" });
  }

  getPhrase(): string {
    return (
      this.command.trigger_phrases.find((p) => p.language === this.selectedLanguage)?.phrase || ""
    );
  }
}
