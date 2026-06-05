export interface WindowInfo {
  id: number;
  pid: number | null;
  title: string;
  app_name: string;
  is_enabled: boolean;
}

export interface AppInfo {
  name: string;
  is_enabled: boolean;
}

export interface DialogData {
  apps: AppInfo[];
}
