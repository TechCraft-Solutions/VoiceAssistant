import { Injectable } from "@angular/core";
import { invoke } from "@tauri-apps/api/core";
import { Response } from "@models/response.model";

export interface WindowInfo {
  id: number;
  title: string;
  app_name: string;
}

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

  async switchToVlmMode(
    windowId: number | null = null,
    captureMode: string = "screen"
  ): Promise<Response<string>> {
    try {
      const result: any = await invoke("switchToVlmMode", {
        windowId: windowId,
        captureMode: captureMode,
      });
      return result;
    } catch (error) {
      console.error("Error switching to VLM mode:", error);
      return {
        status: "error",
        message: `Failed to switch to VLM mode: ${error}`,
        data: "",
      };
    }
  }
}
