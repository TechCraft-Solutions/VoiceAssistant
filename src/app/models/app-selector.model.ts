export interface WindowInfo {
  id: number;
  pid: number | null;
  title: string;
  appName: string;
  isEnabled: boolean;
}

export interface AppInfo {
  name: string;
  isEnabled: boolean;
}

export interface DialogData {
  apps: AppInfo[];
}
