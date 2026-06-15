/* sys lib */
import { bootstrapApplication } from "@angular/platform-browser";

/* app */
import { App } from "./app/app";

/* config */
import { appConfig } from "./app/app.config";

bootstrapApplication(App, appConfig).catch((err) => {
  const error = err instanceof Error ? err : new Error(String(err));
  console.error(err);
});
