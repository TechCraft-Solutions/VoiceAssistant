export interface Command {
  id: string;
  name: string;
  triggerPhrase: string;
  target: string;
  commandType: "open" | "close" | "other";
  position: number;
}
