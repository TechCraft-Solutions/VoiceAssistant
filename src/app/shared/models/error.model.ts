export enum TauriApiErrorCode {
  Timeout = 'TIMEOUT',
  ConnectionFailed = 'CONNECTION_FAILED',
  PermissionDenied = 'PERMISSION_DENIED',
  NotFound = 'NOT_FOUND',
}

export interface TauriApiError {
  code: TauriApiErrorCode;
  message: string;
}

export interface AppError {
  code: string;
  message: string;
  context?: string;
  timestamp: number;
  retryable: boolean;
}

export function isTauriApiError(error: unknown): error is TauriApiError {
  return (
    typeof error === 'object' &&
    error !== null &&
    'code' in error &&
    'message' in error
  );
}
