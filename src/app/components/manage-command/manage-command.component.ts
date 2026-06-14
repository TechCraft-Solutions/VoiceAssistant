/* sys lib */
import {
  Component,
  Input,
  Output,
  EventEmitter,
  OnChanges,
  SimpleChanges,
  ChangeDetectionStrategy,
  inject,
} from "@angular/core";
import { CommonModule } from "@angular/common";
import { FormsModule } from "@angular/forms";

/* materials */
import { MatFormFieldModule } from "@angular/material/form-field";
import { MatInputModule } from "@angular/material/input";
import { MatSelectModule } from "@angular/material/select";
import { MatButtonModule } from "@angular/material/button";
import { MatIconModule } from "@angular/material/icon";

/* models */
import {
  Command,
  CommandTemplateExtended,
  PlatformInfo,
  PlaceholderDefinition,
} from "@models/command.model";
import { LoggingService } from "@services/logging.service";
import { getLoggingService } from "@tauri-apps/logger";

@Component({
  selector: "app-manage-command",
  standalone: true,
  imports: [
    CommonModule,
    FormsModule,
    MatFormFieldModule,
    MatInputModule,
    MatSelectModule,
    MatButtonModule,
    MatIconModule,
  ],
  templateUrl: "./manage-command.component.html",
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ManageCommandComponent implements OnChanges {
  private logger = getLoggingService();

  @Input() showModal: boolean = false;
  @Input() isEditing: boolean = false;
  @Input() editingProgrammatic: boolean = false;
  @Input() templates: CommandTemplateExtended[] = [];
  @Input() platform: PlatformInfo = { os: "linux", is_mobile: false };
  @Input() currentCommand: Command | Omit<Command, "id"> = {
    name: "",
    trigger_phrases: [],
    target: "",
    command_type: "open",
    is_programmatic: false,
    enabled: true,
  };

  @Output() closeModal = new EventEmitter<void>();
  @Output() save = new EventEmitter<Command | Omit<Command, "id">>();

  englishPhrase: string = "";
  russianPhrase: string = "";
  selectedTemplate: CommandTemplateExtended | null = null;
  placeholderValues: { [key: string]: string } = {};

  constructor() {
    this.logger.debug("ManageCommandComponent: Initialized", { context: "ManageCommandComponent" });
  }

  get isCustom(): boolean {
    return this.selectedTemplate === null;
  }

  get showTemplateSelector(): boolean {
    return !this.isEditing && !this.editingProgrammatic;
  }

  get showTargetAndType(): boolean {
    return !this.editingProgrammatic;
  }

  get currentPlaceholderDefinitions(): PlaceholderDefinition[] {
    if (this.editingProgrammatic) {
      return [];
    }
    return this.selectedTemplate?.placeholders || [];
  }

  ngOnChanges(changes: SimpleChanges): void {
    if (changes["isEditing"] && this.isEditing && "trigger_phrases" in this.currentCommand) {
      this.englishPhrase =
        this.currentCommand.trigger_phrases.find((p) => p.language === "English")?.phrase || "";
      this.russianPhrase =
        this.currentCommand.trigger_phrases.find((p) => p.language === "Russian")?.phrase || "";
    } else if (
      changes["showModal"] &&
      this.showModal &&
      !this.isEditing &&
      !this.editingProgrammatic
    ) {
      this.englishPhrase = "";
      this.russianPhrase = "";
      this.selectedTemplate = null;
      this.placeholderValues = {};
    }

    if (this.currentCommand.is_programmatic) {
      this.currentCommand.command_type = "programmatic";
    }
  }

  onTemplateChange(): void {
    if (!this.selectedTemplate) {
      this.resetFormFields();
      return;
    }

    const template = this.selectedTemplate;
    this.currentCommand.name = template.template.name;
    this.currentCommand.command_type = template.template.command_type as Command["command_type"];
    this.currentCommand.is_programmatic = template.is_programmatic;

    const platformTarget = this.getPlatformTarget(template.template.platform_target);
    this.currentCommand.target = platformTarget;

    const englishTp = template.template.trigger_phrases.find((tp) => tp.language === "English");
    const russianTp = template.template.trigger_phrases.find((tp) => tp.language === "Russian");
    this.englishPhrase = englishTp?.phrase_template || "";
    this.russianPhrase = russianTp?.phrase_template || "";

    this.placeholderValues = {};
    for (const placeholder of template.placeholders) {
      this.placeholderValues[placeholder.name] = "";
    }
  }

  private getPlatformTarget(platformTarget: {
    windows: string;
    linux: string;
    macos: string;
    android?: string;
    ios?: string;
  }): string {
    switch (this.platform.os) {
      case "windows":
        return platformTarget.windows;
      case "macos":
        return platformTarget.macos;
      case "android":
        return platformTarget.android || platformTarget.linux;
      case "ios":
        return platformTarget.ios || platformTarget.macos;
      default:
        return platformTarget.linux;
    }
  }

  private replacePlaceholders(text: string): string {
    let result = text;
    for (const [key, value] of Object.entries(this.placeholderValues)) {
      const placeholder = `\${${key}}`;
      result = result.split(placeholder).join(value);
    }
    return result;
  }

  private resetFormFields(): void {
    this.currentCommand = {
      name: "",
      trigger_phrases: [],
      target: "",
      command_type: "open",
      is_programmatic: false,
      enabled: true,
    };
    this.englishPhrase = "";
    this.russianPhrase = "";
    this.placeholderValues = {};
  }

  onSubmit(): void {
    let finalEnglishPhrase = this.englishPhrase;
    let finalRussianPhrase = this.russianPhrase;
    let finalTarget = this.currentCommand.target;

    if (this.selectedTemplate) {
      finalEnglishPhrase = this.replacePlaceholders(this.englishPhrase);
      finalRussianPhrase = this.replacePlaceholders(this.russianPhrase);
      finalTarget = this.replacePlaceholders(finalTarget);
    }

    this.currentCommand.trigger_phrases = [
      { language: "English", phrase: finalEnglishPhrase },
      { language: "Russian", phrase: finalRussianPhrase },
    ];
    this.currentCommand.target = finalTarget;

    if (this.currentCommand.is_programmatic) {
      this.currentCommand.command_type = "programmatic";
    }

    this.logger.debug("Command save requested", {
      context: "ManageCommandComponent",
      name: this.currentCommand.name,
      isEditing: this.isEditing,
    });
    this.save.emit(this.currentCommand);
  }

  onClose(): void {
    this.logger.debug("Modal close requested", { context: "ManageCommandComponent" });
    this.closeModal.emit();
  }

  onCancel(): void {
    this.logger.debug("Modal cancel requested", { context: "ManageCommandComponent" });
    this.closeModal.emit();
  }
}
