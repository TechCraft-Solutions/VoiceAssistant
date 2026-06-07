/* sys lib */
import { Component, OnInit, OnDestroy, ChangeDetectionStrategy } from "@angular/core";
import { CommonModule } from "@angular/common";
import { NgClass } from "@angular/common";
import { Subscription, BehaviorSubject } from "rxjs";

/* materials */
import { MatIconModule } from "@angular/material/icon";

/* services */
import { NotificationService } from "@services/notification.service";
import { ThemeService } from "@services/theme.service";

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
  notifications: NotificationModel[] = [];
  isFocused: boolean = false;
  currentTheme$ = new BehaviorSubject<"light" | "dark">("light");
  private subscription: Subscription = new Subscription();
  private themeSubscription: Subscription = new Subscription();

  constructor(
    private notificationService: NotificationService,
    private themeService: ThemeService
  ) {}

  async ngOnInit() {
    this.subscription.add(
      this.notificationService.notifications.subscribe((notifications) => {
        this.notifications = notifications;
      })
    );

    this.currentTheme$.next(this.themeService.getCurrentTheme());

    if ((window as any).__TAURI__) {
      const { listen } = await import("@tauri-apps/api/event");

      this.themeSubscription.add(
        await listen("theme-change", (event: any) => {
          const newTheme = event.payload.theme || this.themeService.getCurrentTheme();
          this.currentTheme$.next(newTheme);
        })
      );
    }
  }

  ngOnDestroy() {
    this.subscription.unsubscribe();
    this.themeSubscription.unsubscribe();
  }

  onContainerMouseEnter() {
    this.isFocused = true;
  }

  onContainerMouseLeave() {
    this.isFocused = false;
  }

  dismiss(id: string) {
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
