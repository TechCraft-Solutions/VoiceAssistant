import { Component, Input, Output, EventEmitter, ChangeDetectionStrategy } from "@angular/core";
import { CommonModule } from "@angular/common";
import { MatIconModule } from "@angular/material/icon";

@Component({
  selector: "app-accordion",
  standalone: true,
  imports: [CommonModule, MatIconModule],
  templateUrl: "./accordion.component.html",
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
