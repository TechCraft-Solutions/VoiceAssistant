export type Language = "en" | "ru";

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
  enabled?: boolean;
}

export type CommandType = "open" | "execute" | "vlm";
