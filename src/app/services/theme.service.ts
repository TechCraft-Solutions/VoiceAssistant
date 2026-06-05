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
  }

  setTheme(theme: "light" | "dark") {
    this.currentTheme = theme;
    this.currentTheme$.next(theme);
  }

  toggleTheme(): "light" | "dark" {
    const newTheme: "light" | "dark" = this.currentTheme === "light" ? "dark" : "light";
    this.currentTheme = newTheme;
    this.currentTheme$.next(newTheme);
    return newTheme;
  }

  getCurrentTheme(): "light" | "dark" {
    return this.currentTheme;
  }

  getThemeObservable() {
    return this.currentTheme$.asObservable();
  }
}
