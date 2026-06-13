import { Component, Input, ChangeDetectionStrategy, forwardRef } from "@angular/core";
import { CommonModule } from "@angular/common";
import { MatIconModule } from "@angular/material/icon";
import { ControlValueAccessor, NG_VALUE_ACCESSOR, FormsModule } from "@angular/forms";

@Component({
  selector: "app-input",
  standalone: true,
  imports: [CommonModule, MatIconModule, FormsModule],
  providers: [
    {
      provide: NG_VALUE_ACCESSOR,
      useExisting: forwardRef(() => InputComponent),
      multi: true,
    },
  ],
  template: `
    <div class="w-full">
      @if (label) {
        <label class="block text-sm font-medium text-text mb-2">{{ label }}</label>
      }
      <div class="relative">
        @if (icon) {
          <mat-icon
            [fontIcon]="icon"
            class="absolute left-3 top-1/2 -translate-y-1/2 text-text-muted"
          />
        }
        <input
          [type]="type"
          [placeholder]="placeholder"
          [disabled]="disabled"
          [value]="value"
          (input)="onInput($event)"
          (blur)="onTouched()"
          [class]="getInputClasses()"
          class="w-full bg-surface border rounded-xl px-4 py-3 text-text placeholder:text-text-subtle transition-all duration-200 focus:outline-none focus:ring-2 focus:ring-primary/20 disabled:opacity-50 disabled:cursor-not-allowed"
        />
        @if (iconRight) {
          <mat-icon
            [fontIcon]="iconRight"
            class="absolute right-3 top-1/2 -translate-y-1/2 text-text-muted cursor-pointer"
            (click)="onIconRightClick()"
          />
        }
      </div>
      @if (hint && !error) {
        <p class="mt-1.5 text-xs text-text-muted">{{ hint }}</p>
      }
      @if (error) {
        <p class="mt-1.5 text-xs text-error">{{ error }}</p>
      }
    </div>
  `,
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class InputComponent implements ControlValueAccessor {
  @Input() label?: string;
  @Input() hint?: string;
  @Input() error?: string;
  @Input() type: "text" | "password" | "email" | "number" | "search" = "text";
  @Input() placeholder = "";
  @Input() disabled = false;
  @Input() icon?: string;
  @Input() iconRight?: string;

  value = "";
  onChange: (value: string) => void = () => {};
  onTouched: () => void = () => {};

  writeValue(value: string): void {
    this.value = value || "";
  }

  registerOnChange(fn: (value: string) => void): void {
    this.onChange = fn;
  }

  registerOnTouched(fn: () => void): void {
    this.onTouched = fn;
  }

  setDisabledState(isDisabled: boolean): void {
    this.disabled = isDisabled;
  }

  onInput(event: Event): void {
    const target = event.target as HTMLInputElement;
    this.value = target.value;
    this.onChange(this.value);
  }

  onIconRightClick(): void {}

  getInputClasses(): string {
    const classes: string[] = [];
    if (this.icon) classes.push("pl-10");
    if (this.iconRight) classes.push("pr-10");
    if (this.error) classes.push("border-error focus:ring-error/20");
    else classes.push("border-border focus:border-primary");
    return classes.join(" ");
  }
}
