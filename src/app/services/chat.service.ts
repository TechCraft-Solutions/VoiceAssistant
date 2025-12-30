/* sys lib */
import { Injectable } from "@angular/core";
import { BehaviorSubject } from "rxjs";

/* models */
import { ChatMessage } from "@models/chat.model";
import { listen } from "@tauri-apps/api/event";

@Injectable({
  providedIn: "root",
})
export class ChatService {
  private messages$$ = new BehaviorSubject<ChatMessage[]>([]);
  messages$ = this.messages$$.asObservable();

  constructor() {}

  async init() {
    await this.setupListener();
  }

  private async setupListener() {
    await listen("ChatMessage", (event) => {
      const payload = event.payload as { type: string; text: string };
      const newMessage: ChatMessage = {
        id: Date.now().toString(),
        type: payload.type as "request" | "response",
        text: payload.text,
        timestamp: new Date(),
      };
      this.addMessage(newMessage);
    });
  }

  private addMessage(message: ChatMessage) {
    const current = this.messages$$.value;
    this.messages$$.next([...current, message]);
  }

  clearMessages() {
    this.messages$$.next([]);
  }
}
