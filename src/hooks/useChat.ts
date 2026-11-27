/**
 * 聊天逻辑 Hook
 * 封装聊天相关的状态管理和业务逻辑
 * 组件只需调用返回的 state 和 action，无需关心底层通信细节
 */
import { useState, useCallback, useRef } from 'react';
import { sendMessage, getAllMessagesByConversationId } from '@/api/ai';
import type { ChatMessage, BackMessage, ErrorResponse } from '@/types/chat';

/** 生成唯一的会话 ID */
function generateConversationId(): string {
  return `conv-${Date.now()}-${Math.random().toString(36).substring(2, 9)}`;
}

/** Loading 占位消息的固定 ID */
const LOADING_MSG_ID = 'loading-pending';

export function useChat() {
  const [messages, setMessages] = useState<ChatMessage[]>([]);
  const [inputValue, setInputValue] = useState('');
  const [loadingMap, setLoadingMap] = useState<Map<string, boolean>>(new Map());
  const conversationIdRef = useRef<string>(generateConversationId());

  // 获取当前 conversationId 的 loading 状态
  const loading = loadingMap.get(conversationIdRef.current) ?? false;

  // 设置指定 conversationId 的 loading 状态
  const setLoading = useCallback((conversationId: string, isLoading: boolean) => {
    setLoadingMap(prev => {
      const newMap = new Map(prev);
      newMap.set(conversationId, isLoading);
      return newMap;
    });
  }, []);

  /** 发送当前输入框中的消息，返回后端响应（包含可能的 conversation 信息） */
  const send = useCallback(async (
    provider: string,
    model: string,
    sys_prompt: string,
    sys_prompt_id: number | null,
    id?: number | null
  ): Promise<import('@/types/chat').BackMessage | null> => {
    if (!inputValue.trim() || loading) return null;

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
    setLoading(conversation_id, true);

    // 添加一个 loading 状态的 assistant 消息
    const loadingMessage: ChatMessage = {
      id: LOADING_MSG_ID,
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
        sys_prompt_id,
        id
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

      return backMessage;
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

      return null;
    } finally {
      setLoading(conversation_id, false);
    }
  }, [inputValue, loading, setLoading]);

  /** 清空所有消息，可选设置会话 ID */
  const clearMessages = useCallback((newConversationId?: string) => {
    setMessages([]);
    conversationIdRef.current = newConversationId ?? generateConversationId();
  }, []);

  /** 加载指定对话的所有消息 */
  const loadMessages = useCallback(async (conversationId: string) => {
    try {
      // 清空当前消息并设置 conversationId
      conversationIdRef.current = conversationId;
      setMessages([]);
      
      // 从后端获取消息
      const backMessages = await getAllMessagesByConversationId(conversationId);
      
      // 按 id 排序
      const sortedMessages = backMessages.sort((a, b) => a.id - b.id);
      
      // 转换为 ChatMessage 格式
      const chatMessages: ChatMessage[] = sortedMessages.map((msg: BackMessage) => ({
        id: String(msg.id),
        content: msg.msg,
        role: msg.role as 'user' | 'assistant' | 'system',
        conversation_id: conversationId,
        sys_prompt: '',
      }));
      
      // 检查该对话是否有正在处理的请求，如果有则追加 loading 占位消息
      if (loadingMap.get(conversationId)) {
        chatMessages.push({
          id: LOADING_MSG_ID,
          content: '',
          role: 'assistant',
          conversation_id: conversationId,
          sys_prompt: '',
        });
      }
      
      setMessages(chatMessages);
    } catch (err) {
      console.error('Failed to load messages:', err);
    }
  }, [loadingMap]);

  return {
    messages,
    inputValue,
    setInputValue,
    send,
    clearMessages,
    loadMessages,
    loading,
    conversationId: conversationIdRef.current,
  };
}
