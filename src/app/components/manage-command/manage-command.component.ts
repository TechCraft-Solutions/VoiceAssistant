/* sys lib */
import { Component, Input, Output, EventEmitter, OnChanges, SimpleChanges } from "@angular/core";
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
export class ManageCommandComponent implements OnChanges {
  @Input() showModal: boolean = false;
  @Input() isEditing: boolean = false;
  @Input() currentCommand: Command | Omit<Command, "id"> = {
    name: "",
    triggerPhrases: [],
    target: "",
    commandType: "open",
    isProgrammatic: false,
  };

  @Output() closeModal = new EventEmitter<void>();
  @Output() save = new EventEmitter<Command | Omit<Command, "id">>();

  englishPhrase: string = "";
  russianPhrase: string = "";

  ngOnChanges(changes: SimpleChanges): void {
    if (changes["isEditing"] && this.isEditing && "triggerPhrases" in this.currentCommand) {
      this.englishPhrase =
        this.currentCommand.triggerPhrases.find((p) => p.language === "English")?.phrase || "";
      this.russianPhrase =
        this.currentCommand.triggerPhrases.find((p) => p.language === "Russian")?.phrase || "";
    } else {
      this.englishPhrase = "";
      this.russianPhrase = "";
    }

    if (this.currentCommand.isProgrammatic) {
      this.currentCommand.commandType = "programmatic";
    }
  }

  onSubmit(): void {
    this.currentCommand.triggerPhrases = [
      { language: "English", phrase: this.englishPhrase },
      { language: "Russian", phrase: this.russianPhrase },
    ];

    if (this.currentCommand.isProgrammatic) {
      this.currentCommand.commandType = "programmatic";
    }

    this.save.emit(this.currentCommand);
  }

  onClose(): void {
    this.closeModal.emit();
  }

  onCancel(): void {
    this.closeModal.emit();
  }
}
