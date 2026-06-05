import { Language } from "./voice_config.model";

export type CommandType = "open" | "close" | "other" | "programmatic" | "music";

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
