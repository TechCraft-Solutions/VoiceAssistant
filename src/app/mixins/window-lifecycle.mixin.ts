import { SettingsService } from "@services/settings.service";
import { ThemeService } from "@services/theme.service";

type Constructor<T = {}> = new (...args: any[]) => T;

export function WindowLifecycleMixin<TBase extends Constructor>(Base: TBase) {
  return class extends Base {
    protected settingsChangeListener: ((settings: any) => void) | null = null;
    protected windowCloseHandler: (() => Promise<void>) | null = null;

    protected setupSettingsListener(
      settingsService: SettingsService,
      themeService: ThemeService,
      onSettingsChange?: (settings: any) => void
    ): void {
      this.settingsChangeListener = (settings: any) => {
        if (settings && settings.current_theme) {
          themeService.setTheme(settings.current_theme);
        }
        onSettingsChange?.(settings);
      };
      settingsService.addSettingsChangeListener(this.settingsChangeListener);
    }

    protected cleanupSettingsListener(settingsService: SettingsService): void {
      if (this.settingsChangeListener) {
        settingsService.removeSettingsChangeListener(this.settingsChangeListener);
      }
    }

    protected async setupWindowCloseListener(onClose: () => Promise<void> | void): Promise<void> {
      if ((window as any).__TAURI__) {
        const { getCurrentWebviewWindow } = await import("@tauri-apps/api/webviewWindow");
        const currentWindow = getCurrentWebviewWindow();

        this.windowCloseHandler = async () => {
          await onClose();
        };

        currentWindow.onCloseRequested(async (event) => {
          event.preventDefault();
          await this.windowCloseHandler?.();
        });
      }
    }
  };
}

export function SettingsListenerMixin<TBase extends Constructor>(Base: TBase) {
  return class extends Base {
    protected settingsChangeListener: ((settings: any) => void) | null = null;

    protected setupSettingsListener(
      settingsService: SettingsService,
      themeService: ThemeService,
      onSettingsChange?: (settings: any) => void
    ): void {
      this.settingsChangeListener = (settings: any) => {
        if (settings && settings.current_theme) {
          themeService.setTheme(settings.current_theme);
        }
        onSettingsChange?.(settings);
      };
      settingsService.addSettingsChangeListener(this.settingsChangeListener);
    }

    protected cleanupSettingsListener(settingsService: SettingsService): void {
      if (this.settingsChangeListener) {
        settingsService.removeSettingsChangeListener(this.settingsChangeListener);
      }
    }
  };
}
