/* sys lib */
import { Component } from "@angular/core";
import { RouterOutlet } from "@angular/router";

/* services */
import { ThemeService } from "./services/theme.service";

/* components */
import { BottomNav } from "@components/bottom-nav/bottom-nav.component";
import { NotificationComponent } from "@components/notification/notification.component";

@Component({
  selector: "app-root",
  imports: [RouterOutlet, BottomNav, NotificationComponent],
  templateUrl: "./app.html",
})
export class AppComponent {
  constructor(private themeService: ThemeService) {}
}
