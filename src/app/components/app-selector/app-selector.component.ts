/* sys lib */
import { Component, Inject, OnInit } from "@angular/core";
import { CommonModule } from "@angular/common";
import { MAT_DIALOG_DATA, MatDialogModule, MatDialogRef } from "@angular/material/dialog";

/* materials */
import { MatIconModule } from "@angular/material/icon";
import { MatSlideToggleModule } from "@angular/material/slide-toggle";
import { MatButtonModule } from "@angular/material/button";

/* models */
import { AppInfo, DialogData } from "@models/app-selector.model";

/* services */
import { invoke } from "@tauri-apps/api/core";

@Component({
  selector: "app-app-selector",
  standalone: true,
  imports: [CommonModule, MatDialogModule, MatIconModule, MatSlideToggleModule, MatButtonModule],
  templateUrl: "./app-selector.component.html",
})
export class AppSelectorComponent implements OnInit {
  apps: AppInfo[] = [];
  filteredApps: AppInfo[] = [];

  constructor(
    public dialogRef: MatDialogRef<AppSelectorComponent>,
    @Inject(MAT_DIALOG_DATA) public data: DialogData
  ) {}

  async ngOnInit() {
    this.apps = await this.loadApps();

    await this.loadEnabledApps();
    this.filteredApps = [...this.apps];
  }

  async loadApps(): Promise<AppInfo[]> {
    try {
      const response: any = await invoke("listWindows");
      if (response.status !== "success") {
        console.error("Error loading windows:", response.message);
        return [];
      }
      const windows: any[] = response.data;
      const uniqueApps = new Set<string>();
      windows.forEach((window) => {
        if (window.appName) {
          uniqueApps.add(window.appName);
        }

        if (window.title && window.title.trim()) {
          const title = window.title.trim();
          if (title !== window.appName && title.length < 50) {
            uniqueApps.add(`Window: ${title}`);
          }
        }
      });
      const apps = Array.from(uniqueApps).sort();
      return apps.map((name) => ({ name, isEnabled: false }));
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
      this.apps.forEach((app) => {
        app.isEnabled = enabledApps.includes(app.name);
      });
    } catch (error) {
      console.error("Error loading enabled apps:", error);
    }
  }

  toggleApp(app: AppInfo, checked: boolean): void {
    app.isEnabled = checked;
  }

  async saveAndClose(): Promise<void> {
    const enabledApps = this.apps.filter((app) => app.isEnabled).map((app) => app.name);
    try {
      const response: any = await invoke("loadSettings");
      if (response.status !== "success") {
        console.error("Error loading settings for save:", response.message);
        return;
      }
      const settings: any = response.data;
      settings.appAudioWhitelist = enabledApps;
      await invoke("saveSettings", { settings });
      this.dialogRef.close();
    } catch (error) {
      console.error("Error saving app whitelist:", error);
    }
  }

  searchApps(query: string): void {
    if (!query.trim()) {
      this.filteredApps = [...this.apps];
    } else {
      const lowerQuery = query.toLowerCase();
      this.filteredApps = this.apps.filter((app) => app.name.toLowerCase().includes(lowerQuery));
    }
  }

  close(): void {
    this.dialogRef.close();
  }
}
