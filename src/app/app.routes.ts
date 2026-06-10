/* sys lib */
import { Routes } from "@angular/router";

export const routes: Routes = [
  { path: "", redirectTo: "/home", pathMatch: "full" },
  {
    path: "home",
    loadComponent: () => import("@views/home/home.view").then((m) => m.HomeView),
  },
  {
    path: "vlm",
    loadComponent: () => import("@views/vlm/vlm.view").then((m) => m.VlmView),
  },
  {
    path: "settings",
    loadComponent: () => import("@views/settings/settings.view").then((m) => m.SettingsView),
  },
  {
    path: "command",
    loadComponent: () => import("@views/command/command.view").then((m) => m.CommandView),
  },
  {
    path: "character",
    loadComponent: () => import("@views/character/character.view").then((m) => m.CharacterView),
  },
];
