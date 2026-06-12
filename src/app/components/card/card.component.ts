import { Component, Input, ChangeDetectionStrategy, inject } from "@angular/core";
import { CommonModule } from "@angular/common";
import { LoggingService } from "@services/logging.service";

@Component({
  selector: "app-card",
  standalone: true,
  imports: [CommonModule],
  templateUrl: "./card.component.html",
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class CardComponent {
  private logger = inject(LoggingService);

  @Input() variant: "default" | "glass" | "section" = "default";
  @Input() padding = true;
  @Input() hoverable = false;

  constructor() {
    this.logger.debug("CardComponent: Initialized", "CardComponent");
  }

  getCardClasses(): string {
    const base =
      "rounded-lg bg-white dark:bg-gray-800 border border-gray-200 dark:border-gray-700 shadow-sm transition-all duration-200";

    if (this.hoverable) {
      return `${base} hover:shadow-md hover:border-gray-300 dark:hover:border-gray-600`;
    }

    switch (this.variant) {
      case "glass":
        return "border border-white/20 rounded-xl bg-white/10 backdrop-blur-xl shadow-xl";
      case "section":
        return "border border-gray-200 dark:border-gray-700 rounded-xl bg-gray-50 dark:bg-gray-800/50 shadow-md p-6";
      default:
        return base;
    }
  }
}
