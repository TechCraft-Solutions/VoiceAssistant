import { Component, ChangeDetectionStrategy, inject } from "@angular/core";
import { MatIconModule } from "@angular/material/icon";
import { ListeningButtonComponent } from "@components/listening-button/listening-button.component";
import { LoggingService } from "@services/logging.service";

@Component({
  selector: "app-home",
  standalone: true,
  imports: [ListeningButtonComponent, MatIconModule],
  templateUrl: "./home.view.html",
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class HomeView {
  private logger = inject(LoggingService);

  constructor() {
    this.logger.debug("HomeView: Initialized", "HomeView");
  }
}
