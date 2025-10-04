/* sys lib */
import { Injectable, Renderer2, RendererFactory2 } from "@angular/core";

@Injectable({
  providedIn: "root",
})
export class ThemeService {
  private renderer: Renderer2;
  private currentTheme: "light" | "dark" = "light";

  constructor(rendererFactory: RendererFactory2) {
    this.renderer = rendererFactory.createRenderer(null, null);
    this.loadTheme();
  }

  private loadTheme(): void {
    const savedTheme = localStorage.getItem("theme");
    if (savedTheme === "dark") {
      this.setTheme("dark");
    } else {
      this.setTheme("light");
    }
  }

  setTheme(theme: "light" | "dark"): void {
    this.currentTheme = theme;
    if (theme === "dark") {
      this.renderer.addClass(document.documentElement, "dark");
    } else {
      this.renderer.removeClass(document.documentElement, "dark");
    }
    localStorage.setItem("theme", theme);
    import("@tauri-apps/api/core").then(({ invoke }) => {
      invoke("updateSetting", { key: "current_theme", value: theme });
    });
  }

  toggleTheme(): void {
    const newTheme = this.currentTheme === "light" ? "dark" : "light";
    this.setTheme(newTheme);
  }

  getCurrentTheme(): "light" | "dark" {
    return this.currentTheme;
  }
}
