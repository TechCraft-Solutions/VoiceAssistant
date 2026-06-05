import { Injectable } from "@angular/core";
import { BehaviorSubject } from "rxjs";

@Injectable({
  providedIn: "root",
})
export class ThemeService {
  private currentTheme: "light" | "dark" = "light";
  private currentTheme$ = new BehaviorSubject<"light" | "dark">("light");

  initializeTheme(theme: "light" | "dark") {
    this.currentTheme = theme;
    this.currentTheme$.next(theme);
    this.applyThemeToDOM(theme);
  }

  setTheme(theme: "light" | "dark") {
    this.currentTheme = theme;
    this.currentTheme$.next(theme);
    this.applyThemeToDOM(theme);
  }

  toggleTheme(): "light" | "dark" {
    const newTheme: "light" | "dark" = this.currentTheme === "light" ? "dark" : "light";
    this.setTheme(newTheme);
    return newTheme;
  }

  getCurrentTheme(): "light" | "dark" {
    return this.currentTheme;
  }

  getThemeObservable() {
    return this.currentTheme$.asObservable();
  }

  private applyThemeToDOM(theme: "light" | "dark") {
    if (theme === "dark") {
      document.documentElement.classList.add("dark");
    } else {
      document.documentElement.classList.remove("dark");
    }
  }
}
