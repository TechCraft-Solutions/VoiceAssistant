import { Component, Input, ChangeDetectionStrategy } from "@angular/core";
import { CommonModule } from "@angular/common";
import { MatIconModule } from "@angular/material/icon";

type ButtonVariant = "primary" | "secondary" | "danger" | "ghost";
type ButtonSize = "sm" | "md" | "lg";

@Component({
  selector: "app-button",
  standalone: true,
  imports: [CommonModule, MatIconModule],
  template: `
    <button [type]="type" [disabled]="disabled || loading" [class]="getButtonClasses()" class="btn">
      @if (loading) {
        <svg
          class="animate-spin h-4 w-4"
          xmlns="http://www.w3.org/2000/svg"
          fill="none"
          viewBox="0 0 24 24"
        >
          <circle
            class="opacity-25"
            cx="12"
            cy="12"
            r="10"
            stroke="currentColor"
            stroke-width="4"
          ></circle>
          <path
            class="opacity-75"
            fill="currentColor"
            d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.196a8 8 0 010-11.313V12H0c0 6.627 5.373 12 12 12v-4c-6.627 0-12-5.373-12-12h4z"
          ></path>
        </svg>
      }
      @if (icon && !loading) {
        <mat-icon [fontIcon]="icon" class="text-sm" />
      }
      <ng-content />
    </button>
  `,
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
