/* sys lib */
import { Component, Input, Output, EventEmitter } from "@angular/core";
import { CommonModule } from "@angular/common";
import { FormsModule } from "@angular/forms";

/* materials */
import { MatFormFieldModule } from "@angular/material/form-field";
import { MatInputModule } from "@angular/material/input";
import { MatSelectModule } from "@angular/material/select";
import { MatButtonModule } from "@angular/material/button";
import { MatIconModule } from "@angular/material/icon";

/* models */
import { Command } from "@models/command.model";

@Component({
  selector: "app-manage-command",
  standalone: true,
  imports: [
    CommonModule,
    FormsModule,
    MatFormFieldModule,
    MatInputModule,
    MatSelectModule,
    MatButtonModule,
    MatIconModule,
  ],
  templateUrl: "./manage-command.component.html",
})
export class ManageCommandComponent {
  @Input() showModal: boolean = false;
  @Input() isEditing: boolean = false;
  @Input() currentCommand: Command | Omit<Command, "id"> = {
    name: "",
    triggerPhrase: "",
    target: "",
    commandType: "open",
    position: 0,
  };

  @Output() closeModal = new EventEmitter<void>();
  @Output() save = new EventEmitter<Command | Omit<Command, "id">>();

  onSubmit(): void {
    this.save.emit(this.currentCommand);
  }

  onClose(): void {
    this.closeModal.emit();
  }

  onCancel(): void {
    this.closeModal.emit();
  }
}
