/* sys lib */
import { Component, OnInit, OnDestroy, ChangeDetectorRef } from "@angular/core";
import { CommonModule } from "@angular/common";
import { Subscription } from "rxjs";

/* materials */
import { MatIconModule } from "@angular/material/icon";

/* services */
import { ChatService } from "@services/chat.service";

/* models */
import { ChatMessage } from "@models/chat.model";

@Component({
  selector: "app-chat",
  standalone: true,
  imports: [CommonModule, MatIconModule],
  templateUrl: "./chat.component.html",
})
export class ChatComponent implements OnInit, OnDestroy {
  messages: ChatMessage[] = [];
  private subscription: Subscription = new Subscription();

  constructor(
    private chatService: ChatService,
    private cdr: ChangeDetectorRef
  ) {}

  ngOnInit() {
    console.log("ChatComponent ngOnInit");
    this.subscription.add(
      this.chatService.messages$.subscribe((messages) => {
        console.log("ChatComponent messages updated:", messages);
        this.messages = messages;
        this.cdr.detectChanges();
      })
    );
  }

  ngOnDestroy() {
    this.subscription.unsubscribe();
  }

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
