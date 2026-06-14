/* sys lib */
import { Component, OnInit, ChangeDetectionStrategy, signal, inject, Signal } from "@angular/core";
import { toSignal } from "@angular/core/rxjs-interop";
import { CommonModule } from "@angular/common";

/* materials */
import { MatIconModule } from "@angular/material/icon";

/* services */
import { NotificationService } from "@services/notification.service";
import { ThemeService } from "@services/theme.service";
import { LoggingService } from "@services/logging.service";
import { getLoggingService } from "@tauri-apps/logger";

/* models */
import { Notification as NotificationModel } from "@models/notification.model";
import { ThemeChangeEvent } from "@models/settings.model";

@Component({
  selector: "app-notification",
  standalone: true,
  imports: [CommonModule, MatIconModule],
  templateUrl: "./notification.component.html",
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class NotificationComponent implements OnInit {
  private logger = getLoggingService();

  notifications: Signal<NotificationModel[]> = signal([]);
  isFocused = signal(false);
  currentTheme = signal<"light" | "dark">("light");

  constructor(
    private notificationService: NotificationService,
    private themeService: ThemeService
  ) {
    this.logger.debug("NotificationComponent: Initialized", { context: "NotificationComponent" });
    this.notifications = this.notificationService.notifications;
  }

  async ngOnInit() {
    this.currentTheme.set(this.themeService.getCurrentTheme());

    this.currentTheme.set(this.themeService.getCurrentTheme());

    if ((window as any).__TAURI__) {
      const { listen } = await import("@tauri-apps/api/event");

      listen("theme-change", (event: ThemeChangeEvent) => {
        const newTheme = event.payload?.theme || this.themeService.getCurrentTheme();
        this.currentTheme.set(newTheme);
      });
    }
  }

  onContainerMouseEnter() {
    this.isFocused.set(true);
  }

  onContainerMouseLeave() {
    this.isFocused.set(false);
  }

  dismiss(id: string) {
    this.logger.debug("Notification dismissed", { context: "NotificationComponent", id });
    this.notificationService.dismiss(id);
  }

  getIcon(status: string): string {
    switch (status) {
      case "success":
        return "check_circle";
      case "warning":
        return "warning";
      case "error":
        return "error";
      case "info":
      default:
        return "info";
    }
  }

  getIconColor(status: string): string {
    switch (status) {
      case "success":
        return "!text-green-500";
      case "warning":
        return "!text-yellow-500";
      case "error":
        return "!text-red-500";
      case "info":
      default:
        return "!text-blue-500";
    }
  }
}
