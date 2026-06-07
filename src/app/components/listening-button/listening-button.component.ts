/* sys lib */
import { Component, OnInit, ChangeDetectionStrategy } from "@angular/core";
import { CommonModule } from "@angular/common";
import { Observable } from "rxjs";
import { first } from "rxjs/operators";

/* materials */
import { MatIconModule } from "@angular/material/icon";
import { MatSlideToggleModule } from "@angular/material/slide-toggle";
import { MatDialogModule, MatDialog } from "@angular/material/dialog";

/* components */
import { AppSelectorComponent } from "@components/app-selector/app-selector.component";

/* services */
import { VoiceService } from "@services/voice.service";
import { invoke } from "@tauri-apps/api/core";

interface Settings {
  listen_to_app_audio: boolean;
  listeningMode: "microphone" | "microphone_apps" | "apps_only";
}

@Component({
  selector: "app-listening-button",
  standalone: true,
  imports: [CommonModule, MatIconModule, MatSlideToggleModule, MatDialogModule],
  templateUrl: "./listening-button.component.html",
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ListeningButton implements OnInit {
  isListening$: Observable<boolean>;
  listen_to_app_audio: boolean = false;
  listeningMode: "microphone" | "microphone_apps" | "apps_only" = "microphone";

  constructor(
    private voiceService: VoiceService,
    private dialog: MatDialog
  ) {
    this.isListening$ = this.voiceService.isListening$;
  }

  async ngOnInit() {
    await this.loadSettings();
  }

  async loadSettings(): Promise<void> {
    try {
      const response: any = await invoke("load_settings");
      if (response.status === "success") {
        const settings: Settings = response.data;
        this.listen_to_app_audio = settings.listen_to_app_audio || false;
        this.listeningMode = settings.listeningMode || "microphone";
      }
    } catch (error) {
      console.error("Error loading settings:", error);
    }
  }

  async toggleListening(): Promise<void> {
    this.isListening$.pipe(first()).subscribe(async (isListening) => {
      if (isListening) {
        await this.voiceService.stopVoiceRecognition();
      } else {
        if (this.listeningMode === "apps_only") {
          await this.voiceService.startApplicationOnlyRecognition();
        } else {
          const listen_to_app_audio = this.listeningMode === "microphone_apps";
          await this.voiceService.startVoiceRecognition(listen_to_app_audio);
        }
      }
    });
  }

  toggleAppAudio(checked: boolean): void {
    this.listen_to_app_audio = checked;
    this.saveSettings();
  }

  setListeningMode(mode: "microphone" | "microphone_apps" | "apps_only"): void {
    this.listeningMode = mode;
    this.saveSettings();
  }

  async saveSettings(): Promise<void> {
    try {
      const response: any = await invoke("load_settings");
      if (response.status === "success") {
        const settings: any = response.data;
        settings.listen_to_app_audio = this.listen_to_app_audio;
        settings.listeningMode = this.listeningMode;
        await invoke("save_settings", { settings });
      }
    } catch (error) {
      console.error("Error saving settings:", error);
    }
  }

  openAppSelector(): void {
    this.dialog.open(AppSelectorComponent, {
      width: "600px",
      data: {},
    });
  }
}
