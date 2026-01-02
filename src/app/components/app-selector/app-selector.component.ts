/* sys lib */
import { Component, Inject, OnInit } from "@angular/core";
import { CommonModule } from "@angular/common";
import { MAT_DIALOG_DATA, MatDialogModule, MatDialogRef } from "@angular/material/dialog";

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
  imports: [CommonModule, MatDialogModule, MatIconModule, MatSlideToggleModule, MatButtonModule],
  templateUrl: "./app-selector.component.html",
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
      const response: any = await invoke("listWindows");
      if (response.status !== "success") {
        console.error("Error loading windows:", response.message);
        return [];
      }
      const windows: any[] = response.data;
      return windows
        .filter((window) => window.appName && window.appName !== "System")
        .map((window) => ({
          id: window.id,
          pid: window.pid,
          title: window.title || "Untitled",
          appName: window.appName,
          isEnabled: false,
        }))
        .sort((a, b) => a.appName.localeCompare(b.appName));
    } catch (error) {
      console.error("Error loading windows:", error);
      return [];
    }
  }

  async loadEnabledApps(): Promise<void> {
    try {
      const response: any = await invoke("loadSettings");
      if (response.status !== "success") {
        console.error("Error loading settings:", response.message);
        return;
      }
      const settings: any = response.data;
      const enabledApps: string[] = settings.appAudioWhitelist || [];
      this.windows.forEach((window) => {
        window.isEnabled = enabledApps.includes(window.appName);
      });
    } catch (error) {
      console.error("Error loading enabled apps:", error);
    }
  }

  toggleApp(window: WindowInfo, checked: boolean): void {
    window.isEnabled = checked;
  }

  async saveAndClose(): Promise<void> {
    const enabledApps = this.windows
      .filter((window) => window.isEnabled)
      .map((window) => window.appName);
    try {
      const response: any = await invoke("loadSettings");
      if (response.status !== "success") {
        console.error("Error loading settings for save:", response.message);
        return;
      }
      const settings: any = response.data;
      settings.appAudioWhitelist = [...new Set(enabledApps)]; // Remove duplicates
      await invoke("saveSettings", { settings });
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
          window.appName.toLowerCase().includes(lowerQuery)
      );
    }
  }

  close(): void {
    this.dialogRef.close();
  }
}
