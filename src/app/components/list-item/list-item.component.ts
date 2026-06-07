import { Component, Input, Output, EventEmitter, ChangeDetectionStrategy } from "@angular/core";
import { CommonModule } from "@angular/common";
import { MatIconModule } from "@angular/material/icon";
import { MatSlideToggleModule } from "@angular/material/slide-toggle";

@Component({
  selector: "app-list-item",
  standalone: true,
  imports: [CommonModule, MatIconModule, MatSlideToggleModule],
  templateUrl: "./list-item.component.html",
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ListItemComponent {
  @Input() icon?: string;
  @Input() title = "";
  @Input() subtitle?: string;
  @Input() trailing: "toggle" | "icon" | "none" = "none";
  @Input() toggleChecked = false;
  @Input() iconColor: "primary" | "accent" | "warn" = "primary";

  @Output() toggleChange = new EventEmitter<boolean>();
  @Output() clicked = new EventEmitter<void>();

  onToggleChange(checked: boolean): void {
    this.toggleChange.emit(checked);
  }

  onClick(): void {
    this.clicked.emit();
  }

  get iconColorClass(): string {
    switch (this.iconColor) {
      case "accent":
        return "text-pink-500";
      case "warn":
        return "text-red-500";
      default:
        return "text-blue-500";
    }
  }
}
