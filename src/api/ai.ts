/**
 * AI 服务通信层
 * 封装所有与 Rust 后端的 AI 相关 invoke 调用
 */
import { invoke } from '@tauri-apps/api/core';
import type { ChatMessage, BackMessage, Prompt, ConversationResp, LLMConfigIn } from '@/types/chat';
import { handleInvokeError } from '@/lib/utils';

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
  id?: number | null;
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
    sysPromptId: number | null,
    id?: number | null
): Promise<BackMessage> {
    const chatPayload: ChatRequestDto = {
        conversionId,
        userMessage,
        provider,
        modelName,
        sysPrompt,
        sysPromptId,
        id
    };
    
    try {
        return await invoke<BackMessage>('chat_with_agent_comp', {
            chatPayload
        });
    } catch (err) {
        const errorResponse = handleInvokeError(err);
        throw errorResponse;
    }
}


export async function getChatHistory(): Promise<ChatMessage[]> {
  try {
    return await invoke<ChatMessage[]>('get_chat_history');
  } catch (err) {
    const errorResponse = handleInvokeError(err);
    throw errorResponse;
  }
}


export async function auth(): Promise<String> {
  try {
    return await invoke<String>('lb_auth');
  } catch (err) {
    const errorResponse = handleInvokeError(err);
    throw errorResponse;
  }
}

export async function listAiProviders(): Promise<string[]> {
  try {
    return await invoke<string[]>('list_ai_providers');
  } catch (err) {
    const errorResponse = handleInvokeError(err);
    throw errorResponse;
  }
}

export async function listAiModels(provider: string): Promise<string[]> {
  try {
    return await invoke<string[]>('list_llm_by_provider', { provider });
  } catch (err) {
    const errorResponse = handleInvokeError(err);
    throw errorResponse;
  }
}

/**
 * 获取所有 Prompt 列表
 * 对应 Rust 端的 get_all_prompts command
 */
export async function getAllPrompts(): Promise<Prompt[]> {
  try {
    return await invoke<Prompt[]>('get_all_prompts');
  } catch (err) {
    const errorResponse = handleInvokeError(err);
    throw errorResponse;
  }
}

/**
 * 新增或更新 Prompt
 * 对应 Rust 端的 add_or_update_a_prompt command
 * 返回新创建或更新的 prompt 的 id
 */
export async function addOrUpdatePrompt(prompt: Prompt): Promise<number> {
  try {
    return await invoke<number>('add_or_update_a_prompt', { promptPayload: prompt });
  } catch (err) {
    const errorResponse = handleInvokeError(err);
    throw errorResponse;
  }
}

/**
 * 获取所有会话列表
 * 对应 Rust 端的 get_all_conversions command
 */
export async function getAllConversions(): Promise<ConversationResp[]> {
  try {
    return await invoke<ConversationResp[]>('get_all_conversions');
  } catch (err) {
    const errorResponse = handleInvokeError(err);
    throw errorResponse;
  }
}

/**
 * 删除会话
 * 对应 Rust 端的 delete_conversions command
 */
export async function deleteConversions(list: number[]): Promise<number> {
  try {
    return await invoke<number>('delete_conversions', { list });
  } catch (err) {
    const errorResponse = handleInvokeError(err);
    throw errorResponse;
  }
}

/**
 * 获取指定对话的所有消息
 * 对应 Rust 端的 get_all_msg_same_con command
 */
export async function getAllMessagesByConversationId(conversationId: string): Promise<BackMessage[]> {
  try {
    return await invoke<BackMessage[]>('get_all_msg_same_con', { id: conversationId });
  } catch (err) {
    const errorResponse = handleInvokeError(err);
    throw errorResponse;
  }
}

/**
 * 取消当前聊天请求
 * 对应 Rust 端的 cancel_current_chat command
 */
export async function cancelCurrentChat(conId: string): Promise<string> {
  try {
    return await invoke<string>('cancel_current_chat', { conId });
  } catch (err) {
    const errorResponse = handleInvokeError(err);
    throw errorResponse;
  }
}

/**
 * 删除 Prompt
 * 对应 Rust 端的 delete_a_prompt command
 */
export async function deletePrompt(promptPayload: Prompt): Promise<number> {
  try {
    return await invoke<number>('delete_a_prompt', { promptPayload });
  } catch (err) {
    const errorResponse = handleInvokeError(err);
    throw errorResponse;
  }
}

/**
 * 新增或更新 LLM 提供商配置
 * 对应 Rust 端的 add_update_llm_provider command
 */
export async function addUpdateLLMProvider(config: LLMConfigIn): Promise<string> {
  try {
    return await invoke<string>('add_update_llm_provider', {
      conId: {
        api_key: config.apiKey,
        base_url: config.baseUrl,
        provider_name: config.providerName,
        openai_like: config.openaiLike,
        models_list_fetch_url: config.modelsListFetchUrl,
        completions_url: config.completionsUrl,
        responses_url: config.responsesUrl,
        default_thinkable: config.defaultThinkable,
        use_as_default: config.useAsDefault,
      }
    });
  } catch (err) {
    const errorResponse = handleInvokeError(err);
    throw errorResponse;
  }
}