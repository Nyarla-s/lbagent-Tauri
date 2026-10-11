/**
 * AI 服务通信层
 * 封装所有与 Rust 后端的 AI 相关 invoke 调用
 */
import { invoke } from '@tauri-apps/api/core';
import type { ChatMessage, BackMessage, Prompt } from '@/types/chat';

/**
 * 聊天请求参数（对应 Rust 端的 ChatRequestDto）
 */
interface ChatRequestDto {
  conversionId: string;
  userMessage: string;
  provider: string;
  modelName: string;
  sysPrompt: string;
  sysPromptId: number | null;
}

/**
 * 发送消息给 AI 并获取回复
 * 对应 Rust 端的 chat_with_agent_comp command
 */
export async function sendMessage(
    userMessage: string,
    conversionId: string,
    provider: string,
    modelName: string,
    sysPrompt: string,
    sysPromptId: number | null
): Promise<BackMessage> {
    const chatPayload: ChatRequestDto = {
        conversionId,
        userMessage,
        provider,
        modelName,
        sysPrompt,
        sysPromptId
    };
    
    return invoke<BackMessage>('chat_with_agent_comp', {
        chatPayload
    });
}


export async function getChatHistory(): Promise<ChatMessage[]> {
  return invoke<ChatMessage[]>('get_chat_history');
}


export async function auth(): Promise<String> {
  return invoke<String>('lb_auth');
}

export async function listAiProviders(): Promise<string[]> {
  return invoke<string[]>('list_ai_providers');
}

export async function listAiModels(provider: string): Promise<string[]> {
  return invoke<string[]>('list_llm_by_provider', { provider });
}

/**
 * 获取所有 Prompt 列表
 * 对应 Rust 端的 get_all_prompts command
 */
export async function getAllPrompts(): Promise<Prompt[]> {
  return invoke<Prompt[]>('get_all_prompts');
}

/**
 * 新增或更新 Prompt
 * 对应 Rust 端的 add_or_update_a_prompt command
 * 返回新创建或更新的 prompt 的 id
 */
export async function addOrUpdatePrompt(prompt: Prompt): Promise<number> {
  return invoke<number>('add_or_update_a_prompt', { promptPayload: prompt });
}