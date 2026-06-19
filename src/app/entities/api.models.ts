import { Command } from "./command.model";
import { SettingsModel } from "@entities/generated/settings.model";

export interface SettingsResponse {
  status: "success" | "info" | "warning" | "error";
  message: string;
  data: SettingsModel;
}

export interface CommandsResponse {
  status: "success" | "info" | "warning" | "error";
  message: string;
  data: Command[];
}

export interface VoskModelStatus {
  english: string;
  russian: string;
}

export interface WindowStatePayload {
  debug_window_enabled?: boolean;
  character_window_enabled?: boolean;
}

export interface SettingsChangedPayload {
  debug_window_enabled?: boolean;
  character_window_enabled?: boolean;
  current_theme?: "light" | "dark";
  [key: string]: boolean | "light" | "dark" | undefined;
}
