/* sys lib */
import { Injectable } from "@angular/core";
import { invoke } from "@tauri-apps/api/core";

export interface CharacterWindowResponse {
  message: string;
  success: boolean;
}

@Injectable({
  providedIn: "root",
})
export class CharacterWindowService {
  async createCharacterWindow(): Promise<CharacterWindowResponse> {
    try {
      const result = await invoke<string>("createCharacterWindow");
      return { message: result, success: true };
    } catch (error) {
      console.error("Error creating character window:", error);
      return { message: `Error: ${error}`, success: false };
    }
  }

  async showCharacterWindow(): Promise<CharacterWindowResponse> {
    try {
      const result = await invoke<string>("showCharacterWindow");
      return { message: result, success: true };
    } catch (error) {
      console.error("Error showing character window:", error);
      return { message: `Error: ${error}`, success: false };
    }
  }

  async hideCharacterWindow(): Promise<CharacterWindowResponse> {
    try {
      const result = await invoke<string>("hideCharacterWindow");
      return { message: result, success: true };
    } catch (error) {
      console.error("Error hiding character window:", error);
      return { message: `Error: ${error}`, success: false };
    }
  }

  async toggleCharacterWindow(): Promise<CharacterWindowResponse> {
    try {
      const result = await invoke<string>("toggleCharacterWindow");
      return { message: result, success: true };
    } catch (error) {
      console.error("Error toggling character window:", error);
      return { message: `Error: ${error}`, success: false };
    }
  }
}
