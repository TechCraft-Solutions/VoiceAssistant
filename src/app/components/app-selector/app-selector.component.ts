/* sys lib */
import { Component, Inject, OnInit, ChangeDetectionStrategy, inject } from "@angular/core";
import { CommonModule } from "@angular/common";
import { MAT_DIALOG_DATA, MatDialogModule, MatDialogRef } from "@angular/material/dialog";
import { ScrollingModule } from "@angular/cdk/scrolling";

/* materials */
import { MatIconModule } from "@angular/material/icon";
import { MatSlideToggleModule } from "@angular/material/slide-toggle";
import { MatButtonModule } from "@angular/material/button";

/* models */
import { DialogData, WindowInfo } from "@models/app-selector.model";
import { Response } from "@models/generated/response.model";
import { SettingsModel } from "@models/generated/settings.model";

/* services */
import { WindowService } from "@services/window.service";
import { LoggingService } from "@services/logging.service";
import { getLoggingService } from "@tauri-apps/logger";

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
  private windowService = inject(WindowService);
  private logger = getLoggingService();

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
      return await this.windowService.loadWindows();
    } catch (error) {
      this.logger.error("Failed to load windows", error, { context: "AppSelector" });
      return [];
    }
  }

  async loadEnabledApps(): Promise<void> {
    try {
      const settings = await this.windowService.loadSettings();
      const enabledApps: string[] = settings.app_audio_whitelist || [];
      this.windows.forEach((window) => {
        window.is_enabled = enabledApps.includes(window.app_name);
      });
    } catch (error) {
      this.logger.error("Failed to load enabled apps", error, { context: "AppSelector" });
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
      const settings = await this.windowService.loadSettings();
      settings.app_audio_whitelist = [...new Set(enabledApps)];
      await this.windowService.saveSettings(settings);
      this.dialogRef.close();
    } catch (error) {
      this.logger.error("Failed to save app whitelist", error, { context: "AppSelector" });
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
