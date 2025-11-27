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
  }

  initializeTheme(theme: "light" | "dark"): void {
    this.setTheme(theme);
  }

  setTheme(theme: "light" | "dark"): void {
    this.currentTheme = theme;
    if (theme === "dark") {
      this.renderer.addClass(document.documentElement, "dark");
    } else {
      this.renderer.removeClass(document.documentElement, "dark");
    }
    localStorage.setItem("theme", theme);
  }

  toggleTheme(): void {
    const newTheme = this.currentTheme === "light" ? "dark" : "light";
    this.setTheme(newTheme);
  }

  getCurrentTheme(): "light" | "dark" {
    return this.currentTheme;
  }
}
