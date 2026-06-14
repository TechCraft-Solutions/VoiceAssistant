import { Injectable, signal, inject } from "@angular/core";
import { LoggingService } from "@services/logging.service";
import { getLoggingService } from "@tauri-apps/logger";

@Injectable({
  providedIn: "root",
})
export class ThemeService {
  private logger = getLoggingService();
  private readonly _currentTheme = signal<"light" | "dark">("light");

  constructor() {
    this.logger.debug("ThemeService: Initialized", { context: "ThemeService" });
  }

  initializeTheme(theme: "light" | "dark") {
    this.logger.debug("Initializing theme", { context: "ThemeService", theme });
    this._currentTheme.set(theme);
    this.applyThemeToDOM(theme);
  }

  setTheme(theme: "light" | "dark") {
    this.logger.debug("Setting theme", { context: "ThemeService", theme });
    this._currentTheme.set(theme);
    this.applyThemeToDOM(theme);
  }

  toggleTheme(): "light" | "dark" {
    const newTheme: "light" | "dark" = this._currentTheme() === "light" ? "dark" : "light";
    this.setTheme(newTheme);
    return newTheme;
  }

  getCurrentTheme(): "light" | "dark" {
    return this._currentTheme();
  }

  getThemeSignal() {
    return this._currentTheme.asReadonly();
  }

  private applyThemeToDOM(theme: "light" | "dark") {
    if (theme === "dark") {
      document.documentElement.classList.add("dark");
    } else {
      document.documentElement.classList.remove("dark");
    }
  }
}
