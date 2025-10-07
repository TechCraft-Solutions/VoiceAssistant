/* sys lib */
import { Injectable } from "@angular/core";
import { BehaviorSubject, timer, Subscription } from "rxjs";

/* models */
import { Notification, NOTIFICATION_DEFAULT_DURATION } from "@models/notification.model";

@Injectable({
  providedIn: "root",
})
export class NotificationService {
  private notifications$ = new BehaviorSubject<Notification[]>([]);
  private dismissSubscriptions: { [id: string]: Subscription } = {};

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
