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
  template: `
    <div class="tabs">
      @for (tab of tabs; track tab.id) {
        <button [class]="getTabClass(tab.id)" (click)="selectTab(tab.id)" class="tab">
          @if (tab.icon) {
            <span class="material-icons text-sm mr-1">{{ tab.icon }}</span>
          }
          {{ tab.label }}
        </button>
      }
    </div>
  `,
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
      return "tab tab-active";
    }
    return "tab";
  }
}
