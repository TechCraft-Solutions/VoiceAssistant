import { Component, ChangeDetectionStrategy, inject } from "@angular/core";
import { MatIconModule } from "@angular/material/icon";
import { ListeningButtonComponent } from "@components/listening-button/listening-button.component";
import { LoggingService } from "@services/logging.service";
import { getLoggingService } from "@tauri-apps/logger";

@Component({
  selector: "app-home",
  standalone: true,
  imports: [ListeningButtonComponent, MatIconModule],
  templateUrl: "./home.view.html",
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class HomeView {
  private logger = getLoggingService();

  constructor() {
    this.logger.debug("HomeView: Initialized", { context: "HomeView" });
  }
}
