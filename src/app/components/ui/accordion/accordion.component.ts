import { Component, Input, Output, EventEmitter, ChangeDetectionStrategy } from "@angular/core";
import { CommonModule } from "@angular/common";
import { MatIconModule } from "@angular/material/icon";

@Component({
  selector: "app-accordion",
  standalone: true,
  imports: [CommonModule, MatIconModule],
  template: `
    <div class="accordion">
      @for (item of items; track item.id; let i = $index) {
        <div class="accordion-item">
          <button
            class="accordion-header w-full"
            (click)="toggleItem(item.id)"
            [attr.aria-expanded]="expandedItems.includes(item.id)"
          >
            <div class="flex items-center gap-3">
              @if (item.icon) {
                <mat-icon [fontIcon]="item.icon" class="text-primary" />
              }
              <div class="text-left">
                <h3 class="text-text font-semibold">{{ item.title }}</h3>
                @if (item.description) {
                  <p class="text-sm text-text-muted">{{ item.description }}</p>
                }
              </div>
            </div>
            <mat-icon
              fontIcon="expand_more"
              class="accordion-icon"
              [class.rotate-180]="expandedItems.includes(item.id)"
            />
          </button>
          @if (expandedItems.includes(item.id)) {
            <div class="accordion-content animate-slide-down">
              <ng-content [select]="item.id" />
            </div>
          }
        </div>
      }
    </div>
  `,
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class AccordionComponent {
  @Input() items: { id: string; title: string; description?: string; icon?: string }[] = [];
  @Input() allowMultiple = true;
  @Output() itemToggle = new EventEmitter<string>();

  expandedItems: string[] = [];

  toggleItem(itemId: string): void {
    const index = this.expandedItems.indexOf(itemId);
    if (index >= 0) {
      this.expandedItems.splice(index, 1);
    } else {
      if (this.allowMultiple) {
        this.expandedItems.push(itemId);
      } else {
        this.expandedItems = [itemId];
      }
    }
    this.itemToggle.emit(itemId);
  }
}
