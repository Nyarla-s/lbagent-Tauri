/**
 * 聊天逻辑 Hook
 * 封装聊天相关的状态管理和业务逻辑
 * 组件只需调用返回的 state 和 action，无需关心底层通信细节
 */
import { useState, useCallback, useRef } from 'react';
import { sendMessage } from '@/api/ai';
import type { ChatMessage, ErrorResponse } from '@/types/chat';

/** 生成唯一的会话 ID */
function generateConversationId(): string {
  return `conv-${Date.now()}-${Math.random().toString(36).substring(2, 9)}`;
}

export function useChat() {
  const [messages, setMessages] = useState<ChatMessage[]>([]);
  const [inputValue, setInputValue] = useState('');
  const [loading, setLoading] = useState(false);
  const conversationIdRef = useRef<string>(generateConversationId());

  /** 发送当前输入框中的消息 */
  const send = useCallback(async (
    provider: string,
    model: string,
    sys_prompt: string,
    sys_prompt_id: number | null
  ) => {
    if (!inputValue.trim() || loading) return;

    const conversation_id = conversationIdRef.current;
    const userContent = inputValue.trim();

    const userMessage: ChatMessage = {
      id: `user-${Date.now()}`,
      content: userContent,
      role: 'user',
      conversation_id,
      sys_prompt
    };

    // 乐观更新：先把用户消息加入列表
    setMessages(prev => [...prev, userMessage]);
    setInputValue('');
    setLoading(true);

    // 添加一个 loading 状态的 assistant 消息
    const loadingMessage: ChatMessage = {
      id: `loading-${Date.now()}`,
      content: '',
      role: 'assistant',
      conversation_id,
      sys_prompt: " ",
    };
    setMessages(prev => [...prev, loadingMessage]);

    try {
      const backMessage = await sendMessage(
        userContent,
        conversation_id,
        provider,
        model,
        sys_prompt,
        sys_prompt_id
      );

      // 将 BackMessage 转换为 ChatMessage
      const assistantMessage: ChatMessage = {
        id: String(backMessage.id),
        content: backMessage.msg,
        role: 'assistant',
        conversation_id,
          sys_prompt: " ",
      };

      // 替换 loading 消息为真实的 assistant 消息
      setMessages(prev => {
        const newMessages = [...prev];
        const loadingIndex = newMessages.findIndex(m => m.id === loadingMessage.id);
        if (loadingIndex !== -1) {
          newMessages[loadingIndex] = assistantMessage;
        }
        return newMessages;
      });
    } catch (err) {
      // 后端调用失败时，错误已在 API 层打印到控制台
      // 这里替换 loading 消息为错误提示消息
      const errorResponse = err as ErrorResponse;
      const errorMessage: ChatMessage = {
        id: `error-${Date.now()}`,
        content: `发送失败: [${errorResponse.code}] ${errorResponse.message}`,
        role: 'assistant',
        conversation_id,
          sys_prompt: " ",
      };

      // 替换 loading 消息为错误消息
      setMessages(prev => {
        const newMessages = [...prev];
        const loadingIndex = newMessages.findIndex(m => m.id === loadingMessage.id);
        if (loadingIndex !== -1) {
          newMessages[loadingIndex] = errorMessage;
        }
        return newMessages;
      });
    } finally {
      setLoading(false);
    }
  }, [inputValue, loading]);

  /** 清空所有消息并生成新的会话 ID */
  const clearMessages = useCallback(() => {
    setMessages([]);
    conversationIdRef.current = generateConversationId();
  }, []);

  return {
    messages,
    inputValue,
    setInputValue,
    send,
    clearMessages,
    loading,
    conversationId: conversationIdRef.current,
  };
}
