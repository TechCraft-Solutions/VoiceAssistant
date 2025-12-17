export interface TriggerPhrase {
  language: Language;
  phrase: string;
}

export type Language = "English" | "Russian";

export interface Command {
  id: string;
  name: string;
  triggerPhrases: TriggerPhrase[];
  target: string;
  commandType: "open" | "close" | "other" | "programmatic";
  isProgrammatic?: boolean;
  enabled?: boolean;
}
