import { inject } from "@angular/core";
import { LoggingService } from "@services/logging.service";

// Timeouts
export const IDLE_TIMEOUT_MS = 3000;
export const DB_TIMEOUT_MS = 30;
export const INIT_TIMEOUT_MS = 3000;
export const DEFAULT_NOTIFICATION_DURATION = 5000;
export const MAX_LOG_ENTRIES = 1500;
export const MAX_CHAT_MESSAGES = 500;

// Three.js
export const ROTATION_STEP = Math.PI / 12;
export const ROTATION_FULL = Math.PI / 6;

// Command types
export const COMMAND_TYPE_OPEN = "open";
export const COMMAND_TYPE_EXECUTE = "execute";
export const COMMAND_TYPE_VLM = "vlm";
