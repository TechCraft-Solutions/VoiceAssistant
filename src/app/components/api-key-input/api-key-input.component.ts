import { Component, Input, Output, EventEmitter, ChangeDetectionStrategy } from "@angular/core";
import { FormsModule } from "@angular/forms";
import { MatFormFieldModule } from "@angular/material/form-field";
import { MatInputModule } from "@angular/material/input";
import { MatIconModule } from "@angular/material/icon";
import { CommonModule } from "@angular/common";

@Component({
  selector: "app-api-key-input",
  standalone: true,
  imports: [CommonModule, FormsModule, MatFormFieldModule, MatInputModule, MatIconModule],
  templateUrl: "./api-key-input.component.html",
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ApiKeyInputComponent {
  @Input() label: string = "";
  @Input() hint: string = "";
  @Input() value: string = "";
  @Output() valueChange = new EventEmitter<string>();
  showPassword = false;
}
