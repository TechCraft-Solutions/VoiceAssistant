/* sys lib */
import { Injectable, inject, Signal } from "@angular/core";
import { getAppLogger } from "@services/logging.service";

/* models */
import { listen } from "@tauri-apps/api/event";
import { UnifiedStorageService, ChatMessage } from "@core/services/unified-storage.service";

@Injectable({
  providedIn: "root",
})
export class ChatService {
  private logger = getAppLogger();
  private unifiedStorage = inject(UnifiedStorageService);

  readonly messages: Signal<ChatMessage[]>;

  constructor() {
    this.messages = this.unifiedStorage.chatMessages;
  }

  async init() {
    this.logger.debug("ChatService: Initializing", { context: "ChatService" });
    await this.setupListener();
  }

  private async setupListener() {
    this.logger.debug("ChatService: Setting up listener", { context: "ChatService" });
    await listen("ChatMessage", (event) => {
      const payload = event.payload as { type: string; text: string };
      this.unifiedStorage.addChatMessage(payload.type as "request" | "response", payload.text);
    });
  }

  clearMessages() {
    this.logger.debug("ChatService: Clearing messages", { context: "ChatService" });
    this.unifiedStorage.clearChatMessages();
  }
}
