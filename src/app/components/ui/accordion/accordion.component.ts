import { Component, Input, Output, EventEmitter, ChangeDetectionStrategy } from "@angular/core";
import { CommonModule } from "@angular/common";
import { MatIconModule } from "@angular/material/icon";

@Component({
  selector: "app-accordion",
  standalone: true,
  imports: [CommonModule, MatIconModule],
  template: `
    <div class="rounded-xl border border-border overflow-hidden bg-surface">
      @for (item of items; track item.id; let i = $index) {
        <div class="border-b border-border last:border-b-0">
          <button
            class="w-full flex items-center justify-between px-4 py-3 text-left font-medium text-text hover:bg-surface-elevated transition-colors duration-200"
            (click)="toggleItem(item.id)"
            [attr.aria-expanded]="expandedItems.includes(item.id)"
          >
            <div class="flex items-center gap-3">
              @if (item.icon) {
                <mat-icon [fontIcon]="item.icon" class="text-primary" />
              }
              <div class="text-left">
                <h3 class="font-semibold">{{ item.title }}</h3>
                @if (item.description) {
                  <p class="text-sm text-text-muted">{{ item.description }}</p>
                }
              </div>
            </div>
            <mat-icon
              fontIcon="expand_more"
              class="text-text-muted transition-transform duration-300"
              [class.rotate-180]="expandedItems.includes(item.id)"
            />
          </button>
          @if (expandedItems.includes(item.id)) {
            <div class="px-4 pb-4 pt-0 text-text-muted animate-[slideDown_0.3s_ease-out]">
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
