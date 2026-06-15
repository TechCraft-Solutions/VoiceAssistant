export type Status = "success" | "info" | "warning" | "error";

export interface Response<T = unknown> {
  status: Status;
  message: string;
  data: T;
}
