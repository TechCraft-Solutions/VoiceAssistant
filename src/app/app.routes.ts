/* sys lib */
import { Routes } from "@angular/router";

export const routes: Routes = [
  { path: "", redirectTo: "/home", pathMatch: "full" },
  {
    path: "home",
    loadComponent: () => import("@pages/home/home.page").then((m) => m.HomePage),
  },
  {
    path: "vlm",
    loadComponent: () => import("@pages/vlm/vlm.page").then((m) => m.VlmPage),
  },
  {
    path: "settings",
    loadComponent: () => import("@pages/settings/settings.page").then((m) => m.SettingsPage),
  },
  {
    path: "command",
    loadComponent: () => import("@pages/command/command.page").then((m) => m.CommandPage),
  },
  {
    path: "character",
    loadComponent: () => import("@pages/character/character.page").then((m) => m.CharacterPage),
  },
];
