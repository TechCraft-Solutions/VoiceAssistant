/* sys lib */
import { Component, OnInit } from "@angular/core";
import { RouterOutlet } from "@angular/router";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";

/* services */
import { ThemeService } from "@services/theme.service";
import { SettingsService } from "@services/settings.service";

/* components */
import { BottomNav } from "@components/bottom-nav/bottom-nav.component";
import { NotificationComponent } from "@components/notification/notification.component";

@Component({
  selector: "app-root",
  imports: [RouterOutlet, BottomNav, NotificationComponent],
  templateUrl: "./app.html",
})
export class App implements OnInit {
  showBottomNav = true;
  showNotifications = true;

  constructor(
    private themeService: ThemeService,
    private settingsService: SettingsService
  ) {}

  async ngOnInit() {
    try {
      const currentWindow = getCurrentWebviewWindow();
      const windowLabel = await currentWindow.label;

      if (windowLabel === "debug") {
        this.showBottomNav = false;
      }
      if (windowLabel === "character") {
        this.showBottomNav = false;
        this.showNotifications = false;
      }

      const settings = await this.settingsService.loadSettings();
      this.themeService.initializeTheme(settings.currentTheme);
    } catch (error) {
      console.error("Failed to load settings for theme initialization:", error);
      this.themeService.initializeTheme("light");
    }
  }
}
