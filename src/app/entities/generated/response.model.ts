export type ResponseStatus = "success" | "info" | "warning" | "error";

export interface Response<T = unknown> {
  status: ResponseStatus;
  message: string;
  data?: T;
}
