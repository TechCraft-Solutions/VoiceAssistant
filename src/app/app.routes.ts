/* sys lib */
import { Routes } from "@angular/router";

/* views */
import { Home } from "@views/home/home.view";
import { Settings } from "@views/settings/settings.view";
import { CommandView } from "@views/command/command.view";

export const routes: Routes = [
  { path: "", redirectTo: "/home", pathMatch: "full" },
  { path: "home", component: Home },
  { path: "settings", component: Settings },
  { path: "command", component: CommandView },
];
