import { Injectable, signal, inject } from "@angular/core";
import { LoggingService } from "@services/logging.service";

@Injectable({
  providedIn: "root",
})
export class ThemeService {
  private logger = inject(LoggingService);
  private readonly _currentTheme = signal<"light" | "dark">("light");

  constructor() {
    this.logger.debug("ThemeService: Initialized", "ThemeService");
  }

  initializeTheme(theme: "light" | "dark") {
    this.logger.debug("Initializing theme", "ThemeService", { theme });
    this._currentTheme.set(theme);
    this.applyThemeToDOM(theme);
  }

  setTheme(theme: "light" | "dark") {
    this.logger.debug("Setting theme", "ThemeService", { theme });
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

  getThemeObservable() {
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
