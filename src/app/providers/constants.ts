import { DEFAULT_API_PORT, OLLAMA_API_PORT } from "../shared/utils/constants";

export const PROVIDER_ENDPOINTS = {
  openai: "https://api.openai.com/v1",
  deepseek: "https://api.deepseek.com/v1",
  anthropic: "https://api.anthropic.com/v1",
  gemini: "https://generativelanguage.googleapis.com/v1beta",
  grok: "https://api.x.ai/v1",
  qwen: "https://dashscope.aliyuncs.com/compatible-mode/v1",
  ollama: `http://127.0.0.1:${OLLAMA_API_PORT}`,
  lmstudio: `http://127.0.0.1:${DEFAULT_API_PORT}/v1`,
} as const;

export const DEFAULT_MODELS = {
  openai: "gpt-4",
  deepseek: "deepseek-chat",
  anthropic: "claude-3-sonnet-20240229",
  gemini: "gemini-pro",
  grok: "grok-2",
  qwen: "qwen-turbo",
  ollama: "llama2",
  lmstudio: "local-model",
} as const;

export const DEFAULT_TEMPERATURE = 0.7;
export const DEFAULT_MAX_TOKENS = 500;
export const ANTHROPIC_API_VERSION = "2023-06-01";
