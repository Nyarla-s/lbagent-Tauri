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
}

/** 发送消息的请求体 */
export interface SendMessageRequest {
  content: string;
}

/** 发送消息的响应体（与 Rust 后端对齐） */
export interface SendMessageResponse {
  id: string;
  content: string;
  role: ChatRole;
}
