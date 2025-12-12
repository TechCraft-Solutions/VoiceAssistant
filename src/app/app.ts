/* sys lib */
import { Component, OnInit, OnDestroy } from "@angular/core";
import { RouterOutlet, Router, NavigationEnd } from "@angular/router";
import { filter } from "rxjs/operators";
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
export class App implements OnInit, OnDestroy {
  showBottomNav = true;
  showNotifications = true;
  showDebugButton = false;
  showCharacterButton = false;

  private stateChangeCallback = (key: string, value: boolean) => {
    if (key === "debugWindowEnabled") {
      this.showDebugButton = value;
    } else if (key === "characterWindowEnabled") {
      this.showCharacterButton = value;
    }
  };

  private routerSub: any;
  private isOnSubPage = false;

  get showDebug() {
    return this.showDebugButton && !this.isOnSubPage;
  }

  get showCharacter() {
    return this.showCharacterButton && !this.isOnSubPage;
  }

  constructor(
    private themeService: ThemeService,
    private settingsService: SettingsService,
    private router: Router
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

      await this.settingsService.listenersWindows();

      this.showDebugButton = this.settingsService.debugWindowEnabled;
      this.showCharacterButton = this.settingsService.characterWindowEnabled;

      this.settingsService.addStateChangeListener(this.stateChangeCallback);

      this.routerSub = this.router.events
        .pipe(filter((event): event is NavigationEnd => event instanceof NavigationEnd))
        .subscribe((event: NavigationEnd) => {
          this.isOnSubPage = event.url === "/debug" || event.url === "/character";
        });
    } catch (error) {
      console.error("Failed to load settings for theme initialization:", error);
      this.themeService.initializeTheme("light");
    }
  }

  ngOnDestroy() {
    this.settingsService.removeStateChangeListener(this.stateChangeCallback);
    this.settingsService.cleanupListeners();
    this.routerSub?.unsubscribe();
  }

  navigateToDebug() {
    this.router.navigate(["/debug"]);
  }

  navigateToCharacter() {
    this.router.navigate(["/character"]);
  }
}
