/* sys lib */
import {
  Component,
  OnInit,
  ChangeDetectionStrategy,
  inject,
  signal,
  computed,
} from "@angular/core";
import { CommonModule } from "@angular/common";

/* materials */
import { MatIconModule } from "@angular/material/icon";
import { MatSlideToggleModule } from "@angular/material/slide-toggle";
import { MatDialogModule, MatDialog } from "@angular/material/dialog";

/* components */
import { AppSelectorComponent } from "@components/app-selector/app-selector.component";

/* services */
import { VoiceService } from "@services/voice.service";
import { LoggingService } from "@services/logging.service";
import { getLoggingService } from "@tauri-apps/logger";

/* models */
import { SettingsModel } from "@models/generated/settings.model";

@Component({
  selector: "app-listening-button",
  standalone: true,
  imports: [CommonModule, MatIconModule, MatSlideToggleModule, MatDialogModule],
  templateUrl: "./listening-button.component.html",
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ListeningButtonComponent implements OnInit {
  private voiceService = inject(VoiceService);
  private dialog = inject(MatDialog);
  private logger = getLoggingService();

  isListening = computed(() => this.voiceService.isListening());
  listen_to_app_audio: boolean = false;
  listeningMode: "microphone" | "microphone_apps" | "apps_only" = "microphone";

  async ngOnInit() {
    await this.loadSettings();
  }

  async loadSettings(): Promise<void> {
    try {
      const settings = await this.voiceService.loadSettings();
      this.listen_to_app_audio = settings.listen_to_app_audio || false;
      this.listeningMode = settings.listening_mode || "microphone";
    } catch (error) {
      this.logger.error("Failed to load settings", error, { context: "ListeningButton" });
    }
  }

  async toggleListening(): Promise<void> {
    const isListening = this.isListening();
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
      const currentSettings = await this.voiceService.loadSettings();
      const updatedSettings: SettingsModel = {
        ...currentSettings,
        listen_to_app_audio: this.listen_to_app_audio,
        listening_mode: this.listeningMode,
      };
      await this.voiceService.saveSettings(updatedSettings);
    } catch (error) {
      this.logger.error("Failed to save settings", error, { context: "ListeningButton" });
    }
  }

  openAppSelector(): void {
    this.dialog.open(AppSelectorComponent, {
      width: "600px",
      maxHeight: "80vh",
    });
  }
}
