import { ControlValueAccessor } from "@angular/forms";

export abstract class BaseFormControlComponent<T> implements ControlValueAccessor {
  protected abstract _value: T;
  protected abstract _disabled: boolean;

  protected onChange: (value: T) => void = () => {};
  protected onTouched: () => void = () => {};

  writeValue(value: T): void {
    this._value = value as T;
  }

  registerOnChange(fn: (value: T) => void): void {
    this.onChange = fn;
  }

  registerOnTouched(fn: () => void): void {
    this.onTouched = fn;
  }

  setDisabledState(isDisabled: boolean): void {
    this._disabled = isDisabled;
  }

  protected notifyValueChange(): void {
    this.onChange(this._value);
  }

  protected markAsTouched(): void {
    this.onTouched();
  }
}
