type Constructor<T = {}> = new (...args: any[]) => T;

export function WindowCloseListenerMixin<TBase extends Constructor>(Base: TBase) {
  return class extends Base {
    protected windowCloseHandler: (() => Promise<void>) | null = null;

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
