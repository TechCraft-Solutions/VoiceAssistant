import { Component, ChangeDetectionStrategy } from "@angular/core";
import { ListeningButtonComponent } from "@components/listening-button/listening-button.component";

@Component({
  selector: "app-home",
  standalone: true,
  imports: [ListeningButtonComponent],
  templateUrl: "./home.view.html",
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class HomeView {}
