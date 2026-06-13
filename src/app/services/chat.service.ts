/* sys lib */
import { Injectable, inject, signal, Signal } from "@angular/core";

/* models */
import { listen } from "@tauri-apps/api/event";
import { UnifiedStorageService, ChatMessage } from "./core/unified-storage.service";
import { LoggingService } from "@services/logging.service";

@Injectable({
  providedIn: "root",
})
export class ChatService {
  private logger = inject(LoggingService);
  private unifiedStorage = inject(UnifiedStorageService);

  readonly messages: Signal<ChatMessage[]>;

  constructor() {
    this.messages = this.unifiedStorage.chatMessages;
  }

  async init() {
    this.logger.debug("ChatService: Initializing", "ChatService");
    await this.setupListener();
  }

  private async setupListener() {
    this.logger.debug("ChatService: Setting up listener", "ChatService");
    await listen("ChatMessage", (event) => {
      const payload = event.payload as { type: string; text: string };
      this.unifiedStorage.addChatMessage(payload.type as "request" | "response", payload.text);
    });
  }

  clearMessages() {
    this.logger.debug("ChatService: Clearing messages", "ChatService");
    this.unifiedStorage.clearChatMessages();
  }
}
