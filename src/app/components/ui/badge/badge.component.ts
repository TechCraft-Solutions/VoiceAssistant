import { Component, Input, ChangeDetectionStrategy } from "@angular/core";
import { CommonModule } from "@angular/common";

type BadgeVariant = "primary" | "secondary" | "success" | "warning" | "error";
type BadgeDotVariant = "success" | "warning" | "error";

@Component({
  selector: "app-badge",
  standalone: true,
  imports: [CommonModule],
  template: `
    @if (dot) {
      <span class="badge-dot" [class]="getDotClass()"></span>
    } @else {
      <span [class]="getBadgeClasses()">
        <ng-content />
      </span>
    }
  `,
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class BadgeComponent {
  @Input() variant: BadgeVariant | BadgeDotVariant = "primary";
  @Input() dot = false;

  getBadgeClasses(): string {
    return `badge badge-${this.variant}`;
  }

  getDotClass(): string {
    return `badge-dot badge-dot-${this.variant}`;
  }
}
