/* sys lib */
import { Component, OnInit, OnDestroy, ChangeDetectorRef, effect } from "@angular/core";
import { CommonModule } from "@angular/common";

/* materials */
import { MatIconModule } from "@angular/material/icon";

/* services */
import { ChatService } from "@services/chat.service";

/* models */
import { UnifiedStorageService } from "@services/core/unified-storage.service";

@Component({
  selector: "app-chat",
  standalone: true,
  imports: [CommonModule, MatIconModule],
  templateUrl: "./chat.component.html",
})
export class ChatComponent implements OnInit, OnDestroy {
  messages: any[] = [];

  constructor(
    private chatService: ChatService,
    private unifiedStorage: UnifiedStorageService,
    private cdr: ChangeDetectorRef
  ) {
    effect(() => {
      this.messages = this.unifiedStorage.chatMessages();
      this.cdr.detectChanges();
    });
  }

  ngOnInit() {
    console.log("ChatComponent ngOnInit");
  }

  ngOnDestroy() {}

  clearChat() {
    this.chatService.clearMessages();
  }

  getMessageClass(type: "request" | "response"): string {
    if (type === "request") {
      return "bg-blue-100 dark:bg-blue-900 text-blue-800 dark:text-blue-200 self-end";
    } else {
      return "bg-gray-100 dark:bg-gray-700 text-gray-800 dark:text-gray-200 self-start";
    }
  }
}
