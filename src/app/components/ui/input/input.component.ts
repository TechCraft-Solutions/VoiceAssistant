import {
  Component,
  Input,
  Output,
  EventEmitter,
  ChangeDetectionStrategy,
  forwardRef,
} from "@angular/core";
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
    <div class="input-wrapper">
      @if (label) {
        <label class="input-label">{{ label }}</label>
      }
      <div class="relative">
        @if (icon) {
          <mat-icon [fontIcon]="icon" class="input-icon" />
        }
        <input
          [type]="type"
          [placeholder]="placeholder"
          [disabled]="disabled"
          [value]="value"
          (input)="onInput($event)"
          (blur)="onTouched()"
          [class]="getInputClasses()"
          class="input"
        />
        @if (iconRight) {
          <mat-icon
            [fontIcon]="iconRight"
            class="input-icon-right cursor-pointer"
            (click)="onIconRightClick()"
          />
        }
      </div>
      @if (hint) {
        <p class="input-hint">{{ hint }}</p>
      }
      @if (error) {
        <p class="input-hint text-error">{{ error }}</p>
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

  onIconRightClick(): void {
    // Override in parent if needed
  }

  getInputClasses(): string {
    const classes = ["input"];
    if (this.icon) {
      classes.push("input-with-icon");
    }
    if (this.error) {
      classes.push("input-error");
    }
    return classes.join(" ");
  }
}
