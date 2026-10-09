/**
 * AI 服务通信层
 * 封装所有与 Rust 后端的 AI 相关 invoke 调用
 */
import { invoke } from '@tauri-apps/api/core';
import type { ChatMessage } from '@/types/chat';

/**
 * 发送消息给 AI 并获取回复
 * 对应 Rust 端的 send_message command
 */
export async function sendMessage(content: string): Promise<ChatMessage> {
  return invoke<ChatMessage>('send_message', { content });
}


export async function getChatHistory(): Promise<ChatMessage[]> {
  return invoke<ChatMessage[]>('get_chat_history');
}


export async function auth(): Promise<String> {
  return invoke<String>('lb_auth');
}