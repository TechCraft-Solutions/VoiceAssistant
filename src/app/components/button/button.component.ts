import {
  Component,
  Input,
  Output,
  EventEmitter,
  ChangeDetectionStrategy,
  inject,
} from "@angular/core";
import { CommonModule } from "@angular/common";
import { LoggingService } from "@services/logging.service";

@Component({
  selector: "app-button",
  standalone: true,
  imports: [CommonModule],
  templateUrl: "./button.component.html",
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ButtonComponent {
  private logger = inject(LoggingService);

  @Input() variant: "primary" | "secondary" | "danger" = "primary";
  @Input() size: "sm" | "md" | "lg" = "md";
  @Input() disabled = false;
  @Output() clicked = new EventEmitter<void>();

  constructor() {
    this.logger.debug("ButtonComponent: Initialized", "ButtonComponent");
  }

  onClick(event: MouseEvent): void {
    if (!this.disabled) {
      this.logger.debug("Button clicked", "ButtonComponent", { variant: this.variant });
      this.clicked.emit();
    }
  }

  get sizeClasses(): string {
    switch (this.size) {
      case "sm":
        return "px-3 py-1.5 text-sm";
      case "lg":
        return "px-6 py-3 text-lg";
      default:
        return "px-4 py-2";
    }
  }

  get variantClasses(): string {
    switch (this.variant) {
      case "secondary":
        return "bg-gray-200 dark:bg-gray-700 hover:bg-gray-300 dark:hover:bg-gray-600 text-gray-800 dark:text-gray-200";
      case "danger":
        return "bg-red-600 hover:bg-red-700 text-white";
      default:
        return "bg-blue-600 hover:bg-blue-700 text-white";
    }
  }
}
