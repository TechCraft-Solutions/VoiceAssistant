/* sys lib */
import { Component, OnInit } from "@angular/core";
import { CommonModule } from "@angular/common";
import { Observable } from "rxjs";
import { first } from "rxjs/operators";

/* materials */
import { MatIconModule } from "@angular/material/icon";
import { MatSlideToggleModule } from "@angular/material/slide-toggle";

/* services */
import { VoiceService } from "@services/voice.service";
import { invoke } from "@tauri-apps/api/core";

interface Settings {
  listenToAppAudio: boolean;
}

@Component({
  selector: "app-listening-button",
  standalone: true,
  imports: [CommonModule, MatIconModule, MatSlideToggleModule],
  templateUrl: "./listening-button.component.html",
})
export class ListeningButton implements OnInit {
  isListening$: Observable<boolean>;
  listenToAppAudio: boolean = false;

  constructor(private voiceService: VoiceService) {
    this.isListening$ = this.voiceService.isListening$;
  }

  async ngOnInit() {
    await this.loadSettings();
  }

  async loadSettings(): Promise<void> {
    try {
      const settings: Settings = await invoke("loadSettings");
      this.listenToAppAudio = settings.listenToAppAudio || false;
    } catch (error) {
      console.error("Error loading settings:", error);
    }
  }

  async toggleListening(): Promise<void> {
    this.isListening$.pipe(first()).subscribe(async (isListening) => {
      if (isListening) {
        this.voiceService.stopVoiceRecognition();
      } else {
        await this.voiceService.startVoiceRecognitionWithAudioMode(this.listenToAppAudio);
      }
    });
  }

  toggleAppAudio(checked: boolean): void {
    this.listenToAppAudio = checked;
    this.saveSettings();
  }

  async saveSettings(): Promise<void> {
    try {
      const settings: Settings = await invoke("loadSettings");
      settings.listenToAppAudio = this.listenToAppAudio;
      await invoke("saveSettings", { settings });
    } catch (error) {
      console.error("Error saving settings:", error);
    }
  }
}
