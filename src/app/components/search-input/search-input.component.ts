import { Component, Input, Output, EventEmitter } from "@angular/core";
import { CommonModule } from "@angular/common";
import { MatIconModule } from "@angular/material/icon";

@Component({
  selector: "app-search-input",
  standalone: true,
  imports: [CommonModule, MatIconModule],
  templateUrl: "./search-input.component.html",
})
export class SearchInputComponent {
  @Input() placeholder = "Search...";
  @Output() searchChange = new EventEmitter<string>();

  onInput(event: Event): void {
    const value = (event.target as HTMLInputElement).value;
    this.searchChange.emit(value);
  }
}
