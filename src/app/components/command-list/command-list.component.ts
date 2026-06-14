/* sys lib */
import {
  Component,
  EventEmitter,
  Input,
  Output,
  OnChanges,
  SimpleChanges,
  ChangeDetectionStrategy,
  inject,
} from "@angular/core";
import { CommonModule } from "@angular/common";
import { DragDropModule, CdkDragDrop } from "@angular/cdk/drag-drop";

/* materials */
import { MatIconModule } from "@angular/material/icon";

/* models */
import { Command, Language } from "@models/command.model";
import { LoggingService } from "@services/logging.service";
import { getLoggingService } from "@tauri-apps/logger";

/* components */
import { CommandItemComponent } from "@components/command-item/command-item.component";

@Component({
  selector: "app-command-list",
  standalone: true,
  imports: [CommonModule, DragDropModule, MatIconModule, CommandItemComponent],
  templateUrl: "./command-list.component.html",
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class CommandListComponent implements OnChanges {
  private logger = getLoggingService();

  @Input() commands: Command[] = [];
  @Input() selectedLanguage: Language = "English";
  @Input() selectedIds: string[] = [];
  @Output() edit = new EventEmitter<Command>();
  @Output() delete = new EventEmitter<string>();
  @Output() dropped = new EventEmitter<CdkDragDrop<Command[]>>();
  @Output() toggleEnabled = new EventEmitter<{ id: string; enabled: boolean }>();
  @Output() selectionChanged = new EventEmitter<string[]>();

  selectedCommandIds: Set<string> = new Set();
  lastClickedIndex: number = -1;

  constructor() {
    this.logger.debug("CommandListComponent: Initialized", { context: "CommandListComponent" });
  }

  ngOnChanges(changes: SimpleChanges): void {
    if (changes["selectedIds"]) {
      this.selectedCommandIds.clear();
      this.selectedIds.forEach((id) => this.selectedCommandIds.add(id));
      if (this.selectedIds.length === 0) {
        this.lastClickedIndex = -1;
      }
    }
  }

  onEdit(command: Command): void {
    this.logger.debug("Edit command requested", { context: "CommandListComponent", commandId: command.id });
    this.edit.emit(command);
  }

  onDelete(id: string): void {
    this.logger.debug("Delete command requested", { context: "CommandListComponent", commandId: id });
    this.delete.emit(id);
  }

  onDrop(event: CdkDragDrop<Command[]>): void {
    this.logger.debug("Command dropped", {
      context: "CommandListComponent",
      previousIndex: event.previousIndex,
      currentIndex: event.currentIndex,
    });
    this.dropped.emit(event);
  }

  onToggleEnabled(event: { id: string; enabled: boolean }): void {
    this.logger.debug("Toggle command enabled", { context: "CommandListComponent", ...event });
    this.toggleEnabled.emit(event);
  }

  onCommandClick(command: Command, event: MouseEvent): void {
    if (command.is_programmatic) return;

    const commandIndex = this.commands.findIndex((c) => c.id === command.id);

    if (event.shiftKey && this.lastClickedIndex !== -1) {
      const startIndex = Math.min(this.lastClickedIndex, commandIndex);
      const endIndex = Math.max(this.lastClickedIndex, commandIndex);

      let allSelected = true;
      for (let i = startIndex; i <= endIndex; i++) {
        if (
          !this.commands[i].is_programmatic &&
          !this.selectedCommandIds.has(this.commands[i].id)
        ) {
          allSelected = false;
          break;
        }
      }

      if (allSelected) {
        for (let i = startIndex; i <= endIndex; i++) {
          if (!this.commands[i].is_programmatic) {
            this.selectedCommandIds.delete(this.commands[i].id);
          }
        }
      } else {
        for (let i = startIndex; i <= endIndex; i++) {
          if (!this.commands[i].is_programmatic) {
            this.selectedCommandIds.add(this.commands[i].id);
          }
        }
      }
    } else {
      if (this.selectedCommandIds.has(command.id)) {
        this.selectedCommandIds.delete(command.id);
      } else {
        this.selectedCommandIds.add(command.id);
      }
      this.lastClickedIndex = commandIndex;
    }

    this.selectionChanged.emit(Array.from(this.selectedCommandIds));
  }

  isSelected(commandId: string): boolean {
    return this.selectedCommandIds.has(commandId);
  }

  onSelectionChanged(selectedIds: string[]): void {
    this.selectedCommandIds.clear();
    selectedIds.forEach((id) => this.selectedCommandIds.add(id));
    if (selectedIds.length === 0) {
      this.lastClickedIndex = -1;
    }
  }

  clearSelection(): void {
    this.selectedCommandIds.clear();
    this.lastClickedIndex = -1;
    this.selectionChanged.emit([]);
  }
}
