import { Injectable } from "@angular/core";
import { invoke } from "@tauri-apps/api/core";
import { Response } from "@models/generated/response.model";

@Injectable({ providedIn: "root" })
export class ApiCallerService {
  async get<T>(command: string, args?: Record<string, unknown>): Promise<T> {
    const response = await invoke<Response<T>>(command, args);
    if (response.status !== "success") {
      throw new Error(response.message);
    }
    return response.data;
  }

  async post<T>(command: string, args?: Record<string, unknown>): Promise<T> {
    const response = await invoke<Response<T>>(command, args);
    if (response.status !== "success") {
      throw new Error(response.message);
    }
    return response.data;
  }

  async postNoResponse(command: string, args?: Record<string, unknown>): Promise<void> {
    const response = await invoke<Response<void>>(command, args);
    if (response.status !== "success") {
      throw new Error(response.message);
    }
  }
}
