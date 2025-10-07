/* sys lib */
import { Component, OnInit, OnDestroy } from "@angular/core";
import { CommonModule } from "@angular/common";
import { Subscription } from "rxjs";

/* materials */
import { MatIconModule } from "@angular/material/icon";

/* services */
import { NotificationService } from "@services/notification.service";

/* models */
import { Notification as NotificationModel } from "@models/notification.model";

@Component({
  selector: "app-notification",
  standalone: true,
  imports: [CommonModule, MatIconModule],
  templateUrl: "./notification.component.html",
})
export class NotificationComponent implements OnInit, OnDestroy {
  notifications: NotificationModel[] = [];
  private subscription: Subscription = new Subscription();

  constructor(private notificationService: NotificationService) {}

  ngOnInit() {
    this.subscription.add(
      this.notificationService.notifications.subscribe((notifications) => {
        this.notifications = notifications;
      })
    );
  }

  ngOnDestroy() {
    this.subscription.unsubscribe();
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
        return "#4caf50";
      case "warning":
        return "#ff9800";
      case "error":
        return "#f44336";
      case "info":
      default:
        return "#2196f3";
    }
  }
}
