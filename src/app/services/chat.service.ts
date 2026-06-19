/* sys lib */
import { Injectable, inject, Signal } from "@angular/core";

/* entities */
import { listen } from "@tauri-apps/api/event";
import { UnifiedStorageService, ChatMessage } from "@core/services/unified-storage.service";

@Injectable({
  providedIn: "root",
})
export class ChatService {
  private unifiedStorage = inject(UnifiedStorageService);

  readonly messages: Signal<ChatMessage[]>;

  constructor() {
    this.messages = this.unifiedStorage.chatMessages;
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
