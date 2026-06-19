import { Component, Input, ChangeDetectionStrategy } from "@angular/core";
import { CommonModule } from "@angular/common";

type BadgeVariant = "primary" | "secondary" | "success" | "warning" | "error";

@Component({
  selector: "app-badge",
  standalone: true,
  imports: [CommonModule],
  templateUrl: "./badge.component.html",
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class BadgeComponent {
  @Input() variant: BadgeVariant = "primary";
  @Input() dot = false;

  getBadgeClasses(): string {
    const variants: Record<BadgeVariant, string> = {
      primary: "bg-primary/10 text-primary",
      secondary: "bg-secondary/10 text-secondary",
      success: "bg-success/10 text-success",
      warning: "bg-warning/10 text-warning",
      error: "bg-error/10 text-error",
    };
    return variants[this.variant];
  }

  getDotClass(): string {
    const variants: Record<BadgeVariant, string> = {
      primary: "bg-primary",
      secondary: "bg-secondary",
      success: "bg-success",
      warning: "bg-warning",
      error: "bg-error",
    };
    return variants[this.variant];
  }
}
