export interface Notification {
  id: string;
  message: string;
  status: "info" | "success" | "warning" | "error";
  duration?: number;
}

export const NOTIFICATION_DEFAULT_DURATION = 5000;
