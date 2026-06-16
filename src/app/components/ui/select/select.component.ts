import { Component, Input, ChangeDetectionStrategy, forwardRef } from "@angular/core";
import { CommonModule } from "@angular/common";
import { MatIconModule } from "@angular/material/icon";
import { NG_VALUE_ACCESSOR, FormsModule } from "@angular/forms";
import { BaseFormControlComponent } from "../base/base-form-control.component";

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
  templateUrl: "./select.component.html",
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SelectComponent extends BaseFormControlComponent<string> {
  @Input() label?: string;
  @Input() hint?: string;
  @Input() placeholder = "";
  @Input() icon?: string;
  @Input() options: SelectOption[] = [];

  protected _value = "";
  protected _disabled = false;

  get value(): string {
    return this._value;
  }

  get disabled(): boolean {
    return this._disabled;
  }

  override writeValue(value: string): void {
    this._value = value || "";
  }

  override setDisabledState(isDisabled: boolean): void {
    this._disabled = isDisabled;
  }

  onSelect(event: Event): void {
    const target = event.target as HTMLSelectElement;
    this._value = target.value;
    this.notifyValueChange();
  }

  getSelectClasses(): string {
    if (this.icon) return "pl-10 pr-10";
    return "pl-4 pr-10";
  }
}
