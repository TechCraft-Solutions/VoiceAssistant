import { Component } from "@angular/core";
import { ListeningButton } from "@components/listening-button/listening-button.component";

@Component({
  selector: "app-home",
  standalone: true,
  imports: [ListeningButton],
  templateUrl: "./home.view.html",
})
export class Home {}
