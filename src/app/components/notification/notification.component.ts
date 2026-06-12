/* sys lib */
import {
  Component,
  OnInit,
  OnDestroy,
  ChangeDetectionStrategy,
  signal,
  inject,
} from "@angular/core";
import { toObservable } from "@angular/core/rxjs-interop";
import { CommonModule } from "@angular/common";
import { NgClass } from "@angular/common";
import { Subscription } from "rxjs";

/* materials */
import { MatIconModule } from "@angular/material/icon";

/* services */
import { NotificationService } from "@services/notification.service";
import { ThemeService } from "@services/theme.service";
import { LoggingService } from "@services/logging.service";

/* models */
import { Notification as NotificationModel } from "@models/notification.model";

@Component({
  selector: "app-notification",
  standalone: true,
  imports: [CommonModule, MatIconModule, NgClass],
  templateUrl: "./notification.component.html",
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class NotificationComponent implements OnInit, OnDestroy {
  private logger = inject(LoggingService);

  notifications = signal<NotificationModel[]>([]);
  isFocused = signal(false);
  currentTheme = signal<"light" | "dark">("light");
  private subscription: Subscription = new Subscription();
  private themeSubscription: Subscription = new Subscription();

  constructor(
    private notificationService: NotificationService,
    private themeService: ThemeService
  ) {
    this.logger.debug("NotificationComponent: Initialized", "NotificationComponent");
  }

  async ngOnInit() {
    this.subscription.add(
      toObservable(this.notificationService.notifications).subscribe((notifications) => {
        this.notifications.set(notifications);
      })
    );

    this.currentTheme.set(this.themeService.getCurrentTheme());

    if ((window as any).__TAURI__) {
      const { listen } = await import("@tauri-apps/api/event");

      this.themeSubscription.add(
        await listen("theme-change", (event: any) => {
          const newTheme = event.payload.theme || this.themeService.getCurrentTheme();
          this.currentTheme.set(newTheme);
        })
      );
    }
  }

  ngOnDestroy() {
    this.subscription.unsubscribe();
    this.themeSubscription.unsubscribe();
  }

  onContainerMouseEnter() {
    this.isFocused.set(true);
  }

  onContainerMouseLeave() {
    this.isFocused.set(false);
  }

  dismiss(id: string) {
    this.logger.debug("Notification dismissed", "NotificationComponent", { id });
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
