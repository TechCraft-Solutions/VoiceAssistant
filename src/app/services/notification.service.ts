/* sys lib */
import { Injectable, OnDestroy, signal } from "@angular/core";
import { timer, Subscription } from "rxjs";
import { listen } from "@tauri-apps/api/event";

/* entities */
import { Notification, NOTIFICATION_DEFAULT_DURATION } from "@entities/notification.model";
import { Response } from "@entities/generated/response.model";

@Injectable({
  providedIn: "root",
})
export class NotificationService implements OnDestroy {
  private readonly _notifications = signal<Notification[]>([]);
  private dismissSubscriptions: { [id: string]: Subscription } = {};
  private responseSubscription: Subscription = new Subscription();

  constructor() {
    this.setupListener();
  }

  ngOnDestroy() {
    this.responseSubscription.unsubscribe();
  }

  private async setupListener() {
    this.responseSubscription.add(
      await listen<Response>("ResponseNotification", (event) => {
        const response = event.payload;
        const statusMap: { [key: string]: Notification["status"] } = {
          success: "success",
          error: "error",
          info: "info",
          warning: "warning",
        };
        this.show({
          message: response.message,
          status: statusMap[response.status] || "info",
          duration: NOTIFICATION_DEFAULT_DURATION,
        });
      })
    );
  }

  get notifications() {
    return this._notifications.asReadonly();
  }

  show(notification: Omit<Notification, "id">) {
    const id = Date.now().toString();
    const fullNotification: Notification = { ...notification, id };
    const current = this._notifications();
    this._notifications.set([...current, fullNotification]);

    const duration = notification.duration || NOTIFICATION_DEFAULT_DURATION;
    this.dismissSubscriptions[id] = timer(duration).subscribe(() => {
      this.dismiss(id);
    });
  }

  dismiss(id: string) {
    const current = this._notifications();
    this._notifications.set(current.filter((n: Notification) => n.id !== id));
    if (this.dismissSubscriptions[id]) {
      this.dismissSubscriptions[id].unsubscribe();
      delete this.dismissSubscriptions[id];
    }
  }
}
