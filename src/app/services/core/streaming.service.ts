import { Observable } from "rxjs";

export interface StreamingOptions {
  endpoint: string;
  headers: Record<string, string>;
  body: string;
  contentPath?: string;
  doneMarker?: string;
  dataPrefix?: string;
}

export function createStreamingObservable(options: StreamingOptions): Observable<string> {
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
                    const content = eval(`parsed${contentPath ? "." + contentPath : ""}`);
                    if (content) {
                      subscriber.next(content);
                    }
                  } catch (e) {}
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
