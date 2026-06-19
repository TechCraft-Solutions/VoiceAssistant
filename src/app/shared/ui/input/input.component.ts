import { Component, Input, ChangeDetectionStrategy, forwardRef } from "@angular/core";
import { CommonModule } from "@angular/common";
import { MatIconModule } from "@angular/material/icon";
import { NG_VALUE_ACCESSOR, FormsModule } from "@angular/forms";
import { BaseFormControlComponent } from "../base/base-form-control.component";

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
export class InputComponent extends BaseFormControlComponent<string> {
  @Input() label?: string;
  @Input() hint?: string;
  @Input() error?: string;
  @Input() type: "text" | "password" | "email" | "number" | "search" = "text";
  @Input() placeholder = "";
  @Input() icon?: string;
  @Input() iconRight?: string;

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

  onInput(event: Event): void {
    const target = event.target as HTMLInputElement;
    this._value = target.value;
    this.notifyValueChange();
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
