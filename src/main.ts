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
      loggingService?: import("./app/services/logging.service").LoggingService;
    }
  ).loggingService;
  if (loggingService) {
    loggingService.logError(error, "App bootstrap");
  } else {
    console.error(err);
  }
});
