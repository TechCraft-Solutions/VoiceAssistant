import { Component, Input, ChangeDetectionStrategy } from "@angular/core";
import { CommonModule } from "@angular/common";
import { MatIconModule } from "@angular/material/icon";

type ButtonVariant = "primary" | "secondary" | "danger" | "ghost";
type ButtonSize = "sm" | "md" | "lg";

@Component({
  selector: "app-button",
  standalone: true,
  imports: [CommonModule, MatIconModule],
  templateUrl: "./button.component.html",
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ButtonComponent {
  @Input() variant: ButtonVariant = "primary";
  @Input() size: ButtonSize = "md";
  @Input() type: "button" | "submit" | "reset" = "button";
  @Input() disabled = false;
  @Input() loading = false;
  @Input() icon?: string;
  @Input() iconRight?: string;

  getButtonClasses(): string {
    const classes: string[] = [];

    classes.push(`btn-${this.variant}`);

    if (this.size === "sm") {
      classes.push("btn-sm");
    } else if (this.size === "lg") {
      classes.push("btn-lg");
    }

    return classes.join(" ");
  }
}
