import { Component, Input, Output, EventEmitter, ChangeDetectionStrategy } from "@angular/core";
import { CommonModule } from "@angular/common";

export interface Tab {
  id: string;
  label: string;
  icon?: string;
}

@Component({
  selector: "app-tabs",
  standalone: true,
  imports: [CommonModule],
  templateUrl: "./tabs.component.html",
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class TabsComponent {
  @Input() tabs: Tab[] = [];
  @Input() activeTab = "";
  @Output() tabChange = new EventEmitter<string>();

  selectTab(tabId: string): void {
    this.activeTab = tabId;
    this.tabChange.emit(tabId);
  }

  getTabClass(tabId: string): string {
    if (this.activeTab === tabId) {
      return "bg-primary text-white shadow-sm";
    }
    return "text-text-muted hover:text-text hover:bg-surface";
  }
}
