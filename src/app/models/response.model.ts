export interface Response {
  status: "success" | "info" | "warning" | "error";
  message: string;
  data: any;
}
