/* sys lib */
import { Component } from "@angular/core";
import { RouterOutlet } from "@angular/router";
import { BottomNav } from "@components/bottom-nav/bottom-nav.component";
import { ThemeService } from "./services/theme.service";

@Component({
  selector: "app-root",
  imports: [RouterOutlet, BottomNav],
  templateUrl: "./app.html",
})
export class AppComponent {
  constructor(private themeService: ThemeService) {}
}
