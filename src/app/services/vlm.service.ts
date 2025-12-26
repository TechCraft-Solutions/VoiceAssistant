/* sys lib */
import { Injectable } from "@angular/core";
import { invoke } from "@tauri-apps/api/core";
import { Response } from "@models/response.model";

/* models */
import { WindowInfo } from "@models/window.model";

@Injectable({
  providedIn: "root",
})
export class VlmService {
  async listWindows(): Promise<Response<WindowInfo[]>> {
    try {
      const result: any = await invoke("listWindows");
      return result;
    } catch (error) {
      console.error("Error listing windows:", error);
      return {
        status: "error",
        message: `Failed to list windows: ${error}`,
        data: [],
      };
    }
  }

  async processVlmRequest(prompt: string, imageData: string): Promise<Response<string>> {
    try {
      const result: any = await invoke("processVlmRequest", {
        prompt,
        imageData,
      });
      return result;
    } catch (error) {
      console.error("Error processing VLM request:", error);
      return {
        status: "error",
        message: `Failed to process VLM request: ${error}`,
        data: "",
      };
    }
  }

  async startVlmRecognition(
    windowId: number | null = null,
    captureMode: string = "screen"
  ): Promise<Response<any>> {
    try {
      const result: any = await invoke("startVlmRecognition", {
        windowId: windowId,
        captureMode: captureMode,
      });
      return result;
    } catch (error) {
      console.error("Error starting VLM recognition:", error);
      return {
        status: "error",
        message: `Failed to start VLM recognition: ${error}`,
        data: null,
      };
    }
  }

  async stopVlmRecognition(): Promise<Response<any>> {
    try {
      const result: any = await invoke("stopVlmRecognition");
      return result;
    } catch (error) {
      console.error("Error stopping VLM recognition:", error);
      return {
        status: "error",
        message: `Failed to stop VLM recognition: ${error}`,
        data: null,
      };
    }
  }
}
