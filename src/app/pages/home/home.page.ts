import { Component, ChangeDetectionStrategy, inject } from "@angular/core";
import { MatIconModule } from "@angular/material/icon";
import { ListeningButtonComponent } from "@components/listening-button/listening-button.component";

@Component({
  selector: "app-home",
  standalone: true,
  imports: [ListeningButtonComponent, MatIconModule],
  templateUrl: "./home.page.html",
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class HomePage {
  constructor() {}
}
