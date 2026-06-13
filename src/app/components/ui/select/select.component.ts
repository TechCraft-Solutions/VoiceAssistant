import { Component, Input, ChangeDetectionStrategy, forwardRef } from "@angular/core";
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
        <select
          [value]="value"
          [disabled]="disabled"
          (change)="onSelect($event)"
          (blur)="onTouched()"
          [class]="getSelectClasses()"
          class="w-full bg-surface border border-border rounded-xl px-4 py-3 text-text appearance-none cursor-pointer transition-all duration-200 focus:outline-none focus:ring-2 focus:ring-primary/20 focus:border-primary disabled:opacity-50 disabled:cursor-not-allowed"
        >
          @if (placeholder) {
            <option value="" disabled>{{ placeholder }}</option>
          }
          @for (option of options; track option.value) {
            <option [value]="option.value">{{ option.label }}</option>
          }
        </select>
        <mat-icon
          fontIcon="expand_more"
          class="absolute right-3 top-1/2 -translate-y-1/2 text-text-muted pointer-events-none"
        />
      </div>
      @if (hint) {
        <p class="mt-1.5 text-xs text-text-muted">{{ hint }}</p>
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
    if (this.icon) return "pl-10 pr-10";
    return "pl-4 pr-10";
  }
}
