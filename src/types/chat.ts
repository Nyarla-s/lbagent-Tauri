/**
 * 聊天相关类型定义
 */

/** 消息角色 */
export type ChatRole = 'user' | 'assistant' | 'system';

/** 单条聊天消息 */
export interface ChatMessage {
  id: string;
  content: string;
  role: ChatRole;
  conversation_id: string;
  sys_prompt: string
}

/** 后端返回的消息结构（与 Rust BackMessage 对齐） */
export interface BackMessage {
  msg: string;
  id: number;
  role: string;
  conversation?: ConversationResp;
}

/** 发送消息的请求体 */
export interface SendMessageRequest {
  content: string;
  conversation_id: string;
}

/** 发送消息的响应体（与 Rust 后端对齐） */
export interface SendMessageResponse {
  id: string;
  content: string;
  role: ChatRole;
  conversation_id: string;
}

/** Prompt 结构（对应 Rust 端的 Prompt，#[serde(rename_all = "camelCase")]） */
export interface Prompt {
  id: number | null;
  name: string;
  summary: string;
  content: string;
}

/** 后端返回的错误结构（与 Rust ErrorResponse 对齐） */
export interface ErrorResponse {
  code: number;
  message: string;
  trace_id?: string;
}

/** 会话响应结构（对应 Rust 端的 ConversationResp，使用 camelCase） */
export interface ConversationResp {
  id: number | null;
  conversationId: string;
  name: string;
  createdAt: string;
}

/** LLM 提供商配置（对应 Rust 端的 LLMConfigIn） */
export interface LLMConfigIn {
  apiKey: string;
  baseUrl: string;
  providerName: string;
  openaiLike?: boolean;
  modelsListFetchUrl?: string;
  completionsUrl?: string;
  responsesUrl?: string;
  defaultThinkable?: boolean;
  useAsDefault?: boolean;
}
