import {
  Component,
  Input,
  Output,
  EventEmitter,
  ChangeDetectionStrategy,
  inject,
} from "@angular/core";
import { CommonModule } from "@angular/common";
import { MatIconModule } from "@angular/material/icon";
import { LoggingService } from "@services/logging.service";

@Component({
  selector: "app-search-input",
  standalone: true,
  imports: [CommonModule, MatIconModule],
  templateUrl: "./search-input.component.html",
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SearchInputComponent {
  private logger = inject(LoggingService);

  @Input() placeholder = "Search...";
  @Output() searchChange = new EventEmitter<string>();

  constructor() {
    this.logger.debug("SearchInputComponent: Initialized", "SearchInputComponent");
  }

  onInput(event: Event): void {
    const value = (event.target as HTMLInputElement).value;
    this.logger.debug("Search input changed", "SearchInputComponent", { value });
    this.searchChange.emit(value);
  }
}
