/* sys lib */
import { Component, OnInit, OnDestroy } from "@angular/core";
import { CommonModule } from "@angular/common";
import { FormsModule } from "@angular/forms";

/* materials */
import { MatIconModule } from "@angular/material/icon";
import { MatCheckboxModule } from "@angular/material/checkbox";

@Component({
  selector: "app-debug",
  standalone: true,
  imports: [CommonModule, FormsModule, MatIconModule, MatCheckboxModule],
  templateUrl: "./debug.view.html",
  styles: [
    `
      .debug-color {
        color: #9cdcfe;
      }
      .info-color {
        color: #569cd6;
      }
      .warn-color {
        color: #dcc600;
      }
      .error-color {
        color: #f44336;
      }
      .success-color {
        color: #4caf50;
      }

      .dark .debug-color {
        color: #9cdcfe;
      }
      .dark .info-color {
        color: #569cd6;
      }
      .dark .warn-color {
        color: #dcc600;
      }
      .dark .error-color {
        color: #f44336;
      }
      .dark .success-color {
        color: #4caf50;
      }

      .light .debug-color {
        color: #0066cc;
      }
      .light .info-color {
        color: #0066cc;
      }
      .light .warn-color {
        color: #ff9800;
      }
      .light .error-color {
        color: #f44336;
      }
      .light .success-color {
        color: #2e7d32;
      }

      .hidden {
        display: none !important;
      }
    `,
  ],
})
export class DebugView implements OnInit, OnDestroy {
  logs: Array<{ id: string; level: string; message: string; timestamp: Date }> = [];
  filteredLogs: Array<{ id: string; level: string; message: string; timestamp: Date }> = [];
  filters = {
    debug: true,
    info: true,
    warn: true,
    error: true,
    success: true,
  };

  ngOnInit(): void {
    this.setupLogListener();
  }

  ngOnDestroy(): void {}

  setupLogListener(): void {
    const win = window as any;

    if (win.__TAURI__) {
      win.__TAURI__.event.listen("app-log", (event: any) => {
        const logEntry = event.payload;
        this.addLogEntry(logEntry);
      });
    } else {
      console.warn("Tauri API not available. Running in browser mode.");

      this.addLogEntry({
        level: "INFO",
        message: "Tauri API not available. Running in browser mode.",
        timestamp: new Date().toISOString(),
      });
    }
  }

  addLogEntry(logEntry: { level: string; message: string; timestamp: string }): void {
    const newLog = {
      id: Math.random().toString(36).substring(2, 15),
      level: logEntry.level,
      message: logEntry.message,
      timestamp: new Date(logEntry.timestamp),
    };
    this.logs = [newLog, ...this.logs];
    this.updateLogVisibility();
  }

  updateLogVisibility(): void {
    this.filteredLogs = this.logs.filter((log) => this.isLogVisible(log.level));
  }

  isLogVisible(level: string): boolean {
    return this.filters[level.toLowerCase() as keyof typeof this.filters] ?? true;
  }

  clearLogs(): void {
    this.logs = [];
    this.filteredLogs = [];
  }

  copyLogs(): void {
    const logText = this.logs
      .map((log) => `[${log.timestamp.toLocaleString()}] [${log.level}] ${log.message}`)
      .join("\n");

    navigator.clipboard
      .writeText(logText)
      .then(() => {
        console.log("Logs copied to clipboard");
      })
      .catch((err) => {
        console.error("Failed to copy logs:", err);
      });
  }
}
