/* sys lib */
import { Component, Inject, OnInit, ChangeDetectionStrategy } from "@angular/core";
import { CommonModule } from "@angular/common";
import { MAT_DIALOG_DATA, MatDialogModule, MatDialogRef } from "@angular/material/dialog";
import { ScrollingModule } from "@angular/cdk/scrolling";

/* materials */
import { MatIconModule } from "@angular/material/icon";
import { MatSlideToggleModule } from "@angular/material/slide-toggle";
import { MatButtonModule } from "@angular/material/button";

/* models */
import { DialogData, WindowInfo } from "@models/app-selector.model";

/* services */
import { invoke } from "@tauri-apps/api/core";

@Component({
  selector: "app-app-selector",
  standalone: true,
  imports: [
    CommonModule,
    MatDialogModule,
    MatIconModule,
    MatSlideToggleModule,
    MatButtonModule,
    ScrollingModule,
  ],
  templateUrl: "./app-selector.component.html",
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class AppSelectorComponent implements OnInit {
  windows: WindowInfo[] = [];
  filteredWindows: WindowInfo[] = [];

  constructor(
    public dialogRef: MatDialogRef<AppSelectorComponent>,
    @Inject(MAT_DIALOG_DATA) public data: DialogData
  ) {}

  async ngOnInit() {
    this.windows = await this.loadWindows();

    await this.loadEnabledApps();
    this.filteredWindows = [...this.windows];
  }

  async loadWindows(): Promise<WindowInfo[]> {
    try {
      const response: any = await invoke("list_windows");
      if (response.status !== "success") {
        console.error("Error loading windows:", response.message);
        return [];
      }
      const windows: any[] = response.data;
      return windows
        .filter((window) => window.app_name && window.app_name !== "System")
        .map((window) => ({
          id: window.id,
          pid: window.pid,
          title: window.title || "Untitled",
          app_name: window.app_name,
          is_enabled: false,
        }))
        .sort((a, b) => a.app_name.localeCompare(b.app_name));
    } catch (error) {
      console.error("Error loading windows:", error);
      return [];
    }
  }

  async loadEnabledApps(): Promise<void> {
    try {
      const response: any = await invoke("load_settings");
      if (response.status !== "success") {
        console.error("Error loading settings:", response.message);
        return;
      }
      const settings: any = response.data;
      const enabledApps: string[] = settings.app_audio_whitelist || [];
      this.windows.forEach((window) => {
        window.is_enabled = enabledApps.includes(window.app_name);
      });
    } catch (error) {
      console.error("Error loading enabled apps:", error);
    }
  }

  toggleApp(window: WindowInfo, checked: boolean): void {
    window.is_enabled = checked;
  }

  async saveAndClose(): Promise<void> {
    const enabledApps = this.windows
      .filter((window) => window.is_enabled)
      .map((window) => window.app_name);
    try {
      const response: any = await invoke("load_settings");
      if (response.status !== "success") {
        console.error("Error loading settings for save:", response.message);
        return;
      }
      const settings: any = response.data;
      settings.app_audio_whitelist = [...new Set(enabledApps)];
      await invoke("save_settings", { settings });
      this.dialogRef.close();
    } catch (error) {
      console.error("Error saving app whitelist:", error);
    }
  }

  searchApps(query: string): void {
    if (!query.trim()) {
      this.filteredWindows = [...this.windows];
    } else {
      const lowerQuery = query.toLowerCase();
      this.filteredWindows = this.windows.filter(
        (window) =>
          window.title.toLowerCase().includes(lowerQuery) ||
          window.app_name.toLowerCase().includes(lowerQuery)
      );
    }
  }

  close(): void {
    this.dialogRef.close();
  }

  trackByWindowId(index: number, window: WindowInfo): number {
    return window.id;
  }
}
