/* sys lib */
import { Component, ChangeDetectionStrategy, effect, ViewChild, inject } from "@angular/core";
import { CommonModule } from "@angular/common";
import { ScrollingModule } from "@angular/cdk/scrolling";
import { CdkVirtualScrollViewport } from "@angular/cdk/scrolling";

/* materials */
import { MatIconModule } from "@angular/material/icon";

/* services */
import { ChatService } from "@services/chat.service";
import { LoggingService } from "@services/logging.service";
import { getLoggingService } from "@tauri-apps/logger";

/* models */
import { UnifiedStorageService, ChatMessage } from "@services/core/unified-storage.service";

@Component({
  selector: "app-chat",
  standalone: true,
  imports: [CommonModule, MatIconModule, ScrollingModule],
  templateUrl: "./chat.component.html",
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ChatComponent {
  private logger = getLoggingService();
  @ViewChild(CdkVirtualScrollViewport) viewport: CdkVirtualScrollViewport | null = null;

  messages: ChatMessage[] = [];
  private autoScroll = false;
  private scrollScheduled = false;

  constructor(
    private chatService: ChatService,
    private unifiedStorage: UnifiedStorageService
  ) {
    this.logger.debug("ChatComponent: Initialized", { context: "ChatComponent" });
    effect(() => {
      const newMessages = this.unifiedStorage.chatMessages();
      const prevLength = this.messages.length;
      this.messages = newMessages;
      if (
        this.autoScroll &&
        prevLength < newMessages.length &&
        this.viewport &&
        !this.scrollScheduled
      ) {
        this.scrollScheduled = true;
        requestAnimationFrame(() => {
          if (this.viewport) {
            this.viewport.scrollTo({ bottom: 0 });
          }
          this.scrollScheduled = false;
        });
      }
    });
  }

  clearChat() {
    this.logger.debug("ChatComponent: Clearing chat", { context: "ChatComponent" });
    this.chatService.clearMessages();
  }

  getMessageClass(type: "request" | "response"): string {
    if (type === "request") {
      return "bg-blue-100 dark:bg-blue-900 text-blue-800 dark:text-blue-200 self-end";
    } else {
      return "bg-gray-100 dark:bg-gray-700 text-gray-800 dark:text-gray-200 self-start";
    }
  }

  trackByMessageId(index: number, message: { id: string }): string {
    return message.id;
  }

  onScrollViewport(): void {
    if (this.viewport) {
      this.autoScroll = false;
    }
  }
}
