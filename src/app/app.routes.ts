/* sys lib */
import { Routes } from "@angular/router";

/* views */
import { Home } from "@views/home/home.view";
import { Settings } from "@views/settings/settings.view";
import { CommandView } from "@views/command/command.view";
import { KnowledgeView } from "@views/knowledge/knowledge.view";
import { VlmView } from "@views/vlm/vlm.view";
import { DebugView } from "@views/debug/debug.view";

export const routes: Routes = [
  { path: "", redirectTo: "/home", pathMatch: "full" },
  { path: "home", component: Home },
  { path: "vlm", component: VlmView },
  { path: "settings", component: Settings },
  { path: "command", component: CommandView },
  { path: "knowledge", component: KnowledgeView },
  { path: "debug", component: DebugView },
  {
    path: "character",
    loadComponent: () => import("@views/character/character.view").then((m) => m.CharacterView),
  },
];
