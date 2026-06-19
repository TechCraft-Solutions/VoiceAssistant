import { Language } from "@entities/generated/settings.model";

export type { Language };

export type CommandType = string;

export interface TriggerPhrase {
  language: Language;
  phrase: string;
}

export interface Command {
  id: string;
  name: string;
  trigger_phrases: TriggerPhrase[];
  target: string;
  command_type: string;
  is_programmatic: boolean;
  enabled: boolean;
}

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
