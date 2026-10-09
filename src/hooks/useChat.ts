/**
 * 聊天逻辑 Hook
 * 封装聊天相关的状态管理和业务逻辑
 * 组件只需调用返回的 state 和 action，无需关心底层通信细节
 */
import { useState, useCallback } from 'react';
import { sendMessage } from '@/api/ai';
import type { ChatMessage } from '@/types/chat';

export function useChat() {
  const [messages, setMessages] = useState<ChatMessage[]>([]);
  const [inputValue, setInputValue] = useState('');
  const [loading, setLoading] = useState(false);

  /** 发送当前输入框中的消息 */
  const send = useCallback(async () => {
    if (!inputValue.trim() || loading) return;

    const userMessage: ChatMessage = {
      id: `user-${Date.now()}`,
      content: inputValue.trim(),
      role: 'user',
    };

    // 乐观更新：先把用户消息加入列表
    setMessages(prev => [...prev, userMessage]);
    setInputValue('');
    setLoading(true);

    try {
      const reply = await sendMessage(userMessage.content);
      setMessages(prev => [...prev, reply]);
    } catch (err) {
      // 后端调用失败时，插入一条错误提示消息
      const errorMessage: ChatMessage = {
        id: `error-${Date.now()}`,
        content: `发送失败: ${err instanceof Error ? err.message : String(err)}`,
        role: 'assistant',
      };
      setMessages(prev => [...prev, errorMessage]);
    } finally {
      setLoading(false);
    }
  }, [inputValue, loading]);

  /** 清空所有消息 */
  const clearMessages = useCallback(() => {
    setMessages([]);
  }, []);

  return {
    messages,
    inputValue,
    setInputValue,
    send,
    clearMessages,
    loading,
  };
}
