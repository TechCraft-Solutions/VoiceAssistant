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
  templateUrl: "./input.component.html",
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
