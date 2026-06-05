/* sys lib */
import { Injectable, OnDestroy } from "@angular/core";
import { BehaviorSubject, timer, Subscription } from "rxjs";
import { listen } from "@tauri-apps/api/event";

/* models */
import { Notification, NOTIFICATION_DEFAULT_DURATION } from "@models/notification.model";
import { Response } from "@models/generated/response.model";

@Injectable({
  providedIn: "root",
})
export class NotificationService implements OnDestroy {
  private notifications$ = new BehaviorSubject<Notification[]>([]);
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
    return this.notifications$.asObservable();
  }

  show(notification: Omit<Notification, "id">) {
    const id = Date.now().toString();
    const fullNotification: Notification = { ...notification, id };
    const current = this.notifications$.value;
    this.notifications$.next([...current, fullNotification]);

    const duration = notification.duration || NOTIFICATION_DEFAULT_DURATION;
    this.dismissSubscriptions[id] = timer(duration).subscribe(() => {
      this.dismiss(id);
    });
  }

  dismiss(id: string) {
    const current = this.notifications$.value;
    this.notifications$.next(current.filter((n) => n.id !== id));
    if (this.dismissSubscriptions[id]) {
      this.dismissSubscriptions[id].unsubscribe();
      delete this.dismissSubscriptions[id];
    }
  }

  clearAll() {
    this.notifications$.next([]);
    Object.values(this.dismissSubscriptions).forEach((sub) => sub.unsubscribe());
    this.dismissSubscriptions = {};
  }
}
