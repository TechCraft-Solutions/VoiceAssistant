export interface ChatMessage {
  id: string;
  type: "request" | "response";
  text: string;
  timestamp: Date;
}
