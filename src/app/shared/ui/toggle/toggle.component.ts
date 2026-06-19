import {
  Component,
  Input,
  Output,
  EventEmitter,
  ChangeDetectionStrategy,
  forwardRef,
} from "@angular/core";
import { CommonModule } from "@angular/common";
import { NG_VALUE_ACCESSOR } from "@angular/forms";
import { BaseFormControlComponent } from "../base/base-form-control.component";

@Component({
  selector: "app-toggle",
  standalone: true,
  imports: [CommonModule],
  providers: [
    {
      provide: NG_VALUE_ACCESSOR,
      useExisting: forwardRef(() => ToggleComponent),
      multi: true,
    },
  ],
  templateUrl: "./toggle.component.html",
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ToggleComponent extends BaseFormControlComponent<boolean> {
  @Input() set disabled(val: boolean) {
    this._disabled = val;
  }
  @Input() set checked(val: boolean) {
    this._value = !!val;
  }
  @Output() changed = new EventEmitter<boolean>();

  protected _value = false;
  protected _disabled = false;

  get checked(): boolean {
    return this._value;
  }

  get disabled(): boolean {
    return this._disabled;
  }

  override writeValue(value: boolean): void {
    this._value = !!value;
  }

  onToggle(event: Event): void {
    const target = event.target as HTMLInputElement;
    this._value = target.checked;
    this.notifyValueChange();
    this.changed.emit(this._value);
  }
}
