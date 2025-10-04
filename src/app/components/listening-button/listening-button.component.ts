/* sys lib */
import { Component } from "@angular/core";
import { CommonModule } from "@angular/common";
import { Observable } from "rxjs";
import { first } from "rxjs/operators";

/* materials */
import { MatIconModule } from "@angular/material/icon";

/* services */
import { VoiceService } from "@services/voice.service";

@Component({
  selector: "app-listening-button",
  standalone: true,
  imports: [CommonModule, MatIconModule],
  templateUrl: "./listening-button.component.html",
  styleUrls: ["./listening-button.component.scss"],
})
export class ListeningButton {
  isListening$: Observable<boolean>;

  constructor(private voiceService: VoiceService) {
    this.isListening$ = this.voiceService.isListening$;
  }

  toggleListening(): void {
    this.isListening$.pipe(first()).subscribe((isListening) => {
      if (isListening) {
        this.voiceService.stopVoiceRecognition();
      } else {
        this.voiceService.startVoiceRecognition();
      }
    });
  }
}
