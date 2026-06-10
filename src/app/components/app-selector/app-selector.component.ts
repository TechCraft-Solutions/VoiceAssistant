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
  private logger = inject(LoggingService);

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
      this.logger.error("Failed to load windows", "AppSelector", { error });
      return [];
    }
  }

  async loadEnabledApps(): Promise<void> {
    try {
      const response = await this.windowService.loadSettings();
      const settings: SettingsModel = response.data;
      const enabledApps: string[] = settings.app_audio_whitelist || [];
      this.windows.forEach((window) => {
        window.is_enabled = enabledApps.includes(window.app_name);
      });
    } catch (error) {
      this.logger.error("Failed to load enabled apps", "AppSelector", { error });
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
      const response = await this.windowService.loadSettings();
      const settings: SettingsModel = response.data;
      settings.app_audio_whitelist = [...new Set(enabledApps)];
      await this.windowService.saveSettings(settings);
      this.dialogRef.close();
    } catch (error) {
      this.logger.error("Failed to save app whitelist", "AppSelector", { error });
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
