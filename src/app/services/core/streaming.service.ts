import { Observable } from "rxjs";
import { LoggingService } from "@services/logging.service";
import { getLoggingService } from "@tauri-apps/logger";

export interface StreamingOptions {
  endpoint: string;
  headers: Record<string, string>;
  body: string;
  contentPath?: string;
  doneMarker?: string;
  dataPrefix?: string;
}

function getNestedValue(obj: object, path: string): unknown {
  return path.split(".").reduce((acc: unknown, part) => {
    if (acc && typeof acc === "object" && part in acc) {
      return (acc as Record<string, unknown>)[part];
    }
    return undefined;
  }, obj);
}

export function createStreamingObservable(
  options: StreamingOptions,
  loggingService?: LoggingService
): Observable<string> {
  const {
    endpoint,
    headers,
    body,
    contentPath = "choices[0].delta.content",
    doneMarker = "[DONE]",
    dataPrefix = "data: ",
  } = options;

  return new Observable((subscriber) => {
    fetch(endpoint, {
      method: "POST",
      headers,
      body,
    })
      .then((response) => {
        if (!response.ok) {
          throw new Error(`Streaming error: ${response.status}`);
        }
        const reader = response.body?.getReader();
        if (!reader) throw new Error("No response body");

        const decoder = new TextDecoder();
        const readStream = () => {
          reader.read().then(({ done, value }) => {
            if (done) {
              subscriber.complete();
              return;
            }

            const chunk = decoder.decode(value);
            const lines = chunk.split("\n");

            for (const line of lines) {
              if (line.startsWith(dataPrefix)) {
                const data = line.slice(dataPrefix.length);
                if (data !== doneMarker) {
                  try {
                    const parsed = JSON.parse(data);
                    const content = contentPath ? getNestedValue(parsed, contentPath) : parsed;
                    if (content) {
                      subscriber.next(content);
                    }
                  } catch (e) {
                    loggingService?.warn("[Streaming] Parse error", { context: "StreamingService", error: e });
                  }
                }
              }
            }

            readStream();
          });
        };

        readStream();
      })
      .catch((error) => subscriber.error(error));
  });
}
