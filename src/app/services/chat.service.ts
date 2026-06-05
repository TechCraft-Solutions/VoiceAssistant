/* sys lib */
import { Injectable } from "@angular/core";

/* models */
import { listen } from "@tauri-apps/api/event";
import { UnifiedStorageService, ChatMessage } from "./core/unified-storage.service";

@Injectable({
  providedIn: "root",
})
export class ChatService {
  messages$;

  constructor(private unifiedStorage: UnifiedStorageService) {
    this.messages$ = this.unifiedStorage.chatMessages;
  }

  async init() {
    await this.setupListener();
  }

  private async setupListener() {
    await listen("ChatMessage", (event) => {
      const payload = event.payload as { type: string; text: string };
      this.unifiedStorage.addChatMessage(payload.type as "request" | "response", payload.text);
    });
  }

  clearMessages() {
    this.unifiedStorage.clearChatMessages();
  }
}
