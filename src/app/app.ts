/* sys lib */
import { Component, OnInit, OnDestroy, ChangeDetectionStrategy } from "@angular/core";
import { RouterOutlet, Router, NavigationEnd } from "@angular/router";
import { filter } from "rxjs/operators";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";

/* materials */
import { MatIconModule } from "@angular/material/icon";

/* services */
import { ThemeService } from "@services/theme.service";
import { SettingsService } from "@services/settings.service";
import { ChatService } from "@services/chat.service";

/* components */
import { BottomNav } from "@components/bottom-nav/bottom-nav.component";
import { NotificationComponent } from "@components/notification/notification.component";
import { ChatComponent } from "@components/chat/chat.component";

@Component({
  selector: "app-root",
  imports: [RouterOutlet, BottomNav, NotificationComponent, ChatComponent, MatIconModule],
  templateUrl: "./app.html",
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class App implements OnInit, OnDestroy {
  showBottomNav = true;
  showNotifications = true;
  showDebugButton = false;
  showCharacterButton = false;
  showChatButton = true;
  showChatWindow = false;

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

  get showChat() {
    return this.showChatButton && !this.isOnSubPage;
  }

  constructor(
    private themeService: ThemeService,
    private settingsService: SettingsService,
    private router: Router,
    private chatService: ChatService
  ) {}

  async ngOnInit() {
    try {
      const currentWindow = getCurrentWebviewWindow();
      const windowLabel = await currentWindow.label;

      if (windowLabel === "debug") {
        this.showBottomNav = false;
        this.showChatButton = false;
      }
      if (windowLabel === "character") {
        this.showBottomNav = false;
        this.showNotifications = false;
        this.showChatButton = false;
      }

      const settings = await this.settingsService.loadSettings();
      this.themeService.initializeTheme(settings.current_theme as "light" | "dark");

      await this.settingsService.listenersWindows();

      this.showDebugButton = this.settingsService.debugWindowEnabled;
      this.showCharacterButton = this.settingsService.characterWindowEnabled;

      this.settingsService.addStateChangeListener(this.stateChangeCallback);

      await this.chatService.init();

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

  toggleChat() {
    this.showChatWindow = !this.showChatWindow;
  }
}
