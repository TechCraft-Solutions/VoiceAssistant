export type Status = "success" | "info" | "warning" | "error";

export interface Response<T = any> {
  status: Status;
  message: string;
  data: T;
}
