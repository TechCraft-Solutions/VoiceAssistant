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

export interface SelectOption {
  value: string;
  label: string;
}

@Component({
  selector: "app-select",
  standalone: true,
  imports: [CommonModule, MatIconModule, FormsModule],
  providers: [
    {
      provide: NG_VALUE_ACCESSOR,
      useExisting: forwardRef(() => SelectComponent),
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
        <select
          [value]="value"
          [disabled]="disabled"
          (change)="onSelect($event)"
          (blur)="onTouched()"
          [class]="getSelectClasses()"
          class="select"
        >
          @if (placeholder) {
            <option value="" disabled>{{ placeholder }}</option>
          }
          @for (option of options; track option.value) {
            <option [value]="option.value">{{ option.label }}</option>
          }
        </select>
      </div>
      @if (hint) {
        <p class="input-hint">{{ hint }}</p>
      }
    </div>
  `,
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SelectComponent implements ControlValueAccessor {
  @Input() label?: string;
  @Input() hint?: string;
  @Input() placeholder = "";
  @Input() disabled = false;
  @Input() icon?: string;
  @Input() options: SelectOption[] = [];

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

  onSelect(event: Event): void {
    const target = event.target as HTMLSelectElement;
    this.value = target.value;
    this.onChange(this.value);
  }

  getSelectClasses(): string {
    const classes = ["select"];
    if (this.icon) {
      classes.push("input-with-icon");
    }
    return classes.join(" ");
  }
}
