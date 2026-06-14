/* sys lib */
import { bootstrapApplication } from "@angular/platform-browser";

/* app */
import { App } from "./app/app";

/* config */
import { appConfig } from "./app/app.config";

bootstrapApplication(App, appConfig).catch((err) => {
  const error = err instanceof Error ? err : new Error(String(err));
  const loggingService = (
    window as unknown as {
      loggingService?: import("./app/shared/services/logging.service").LoggingService;
    }
  ).loggingService;
  if (loggingService) {
    loggingService.error("App bootstrap failed", error, { source: "App" });
  } else {
    console.error(err);
  }
});
