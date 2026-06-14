import { Language } from "@shared/models/voice_config.model";
import { Command, CommandType, TriggerPhrase } from "@shared/models/command.model";

export type { Language };

export interface PlatformTarget {
  windows: string;
  linux: string;
  macos: string;
  android?: string;
  ios?: string;
}

export interface TriggerPhraseTemplate {
  language: Language;
  phrase_template: string;
}

export interface CommandTemplate {
  id: string;
  name: string;
  description: string;
  command_type: string;
  platform_target: PlatformTarget;
  trigger_phrases: TriggerPhraseTemplate[];
}

export interface PlaceholderDefinition {
  name: string;
  display_name: string;
  description: string;
}

export interface CommandTemplateExtended {
  template: CommandTemplate;
  placeholders: PlaceholderDefinition[];
  is_programmatic: boolean;
}

export interface PlatformInfo {
  os: string;
  is_mobile: boolean;
}

export type { Command, CommandType, TriggerPhrase };
