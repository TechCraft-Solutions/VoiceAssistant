import { DEFAULT_NOTIFICATION_DURATION } from "@shared/utils/constants";

export interface Notification {
  id: string;
  message: string;
  status: "info" | "success" | "warning" | "error";
  duration?: number;
}

export const NOTIFICATION_DEFAULT_DURATION = DEFAULT_NOTIFICATION_DURATION;
