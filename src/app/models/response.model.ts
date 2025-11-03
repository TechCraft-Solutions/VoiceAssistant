export interface Response<T = any> {
  status: "success" | "info" | "warning" | "error";
  message: string;
  data: T;
}
