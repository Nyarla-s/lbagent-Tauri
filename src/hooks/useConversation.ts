/**
 * 会话管理 Hook
 * 封装会话列表的状态管理和业务逻辑
 */
import { useState, useCallback, useEffect } from 'react';
import { getAllConversions, deleteConversions } from '@/api/ai';
import type { ConversationResp } from '@/types/chat';

export function useConversation() {
  const [conversations, setConversations] = useState<ConversationResp[]>([]);
  const [selectedConversationId, setSelectedConversationId] = useState<number | null>(null);

  // 加载会话列表
  const loadConversations = useCallback(async () => {
    try {
      const data = await getAllConversions();
      // 按创建时间从先到后正序排列
      const sorted = data.sort((a, b) =>
        new Date(a.createdAt).getTime() - new Date(b.createdAt).getTime()
      );
      setConversations(sorted);
    } catch (err) {
      console.error('Failed to load conversations:', err);
    }
  }, []);

  useEffect(() => {
    loadConversations();
  }, [loadConversations]);

  // 添加新对话到列表并选中
  const addConversation = useCallback((conversation: ConversationResp) => {
    setConversations(prev => [...prev, conversation]);
    setSelectedConversationId(conversation.id);
  }, []);

  // 删除会话
  const deleteConversation = useCallback(async (id: number) => {
    try {
      await deleteConversions([id]);
      if (selectedConversationId === id) {
        setSelectedConversationId(null);
      }
      await loadConversations();
    } catch (err) {
      console.error('Failed to delete conversation:', err);
    }
  }, [selectedConversationId, loadConversations]);

  // 选中会话
  const selectConversation = useCallback((id: number | null) => {
    setSelectedConversationId(id);
  }, []);

  // 根据 conversationId 字符串更新会话的 id 和 name，并同步更新选中状态
  const updateConversationByConversationId = useCallback((conversationIdStr: string, newId: number, newName: string) => {
    setConversations(prev => {
      const target = prev.find(conv => conv.conversationId === conversationIdStr);
      if (target) {
        // 如果当前选中的是这个会话（通过 conversationId 匹配），同步更新选中 ID
        setSelectedConversationId(currentSelected => 
          currentSelected === target.id ? newId : currentSelected
        );
      }
      return prev.map(conv =>
        conv.conversationId === conversationIdStr
          ? { ...conv, id: newId, name: newName }
          : conv
      );
    });
  }, []);

  return {
    conversations,
    selectedConversationId,
    loadConversations,
    addConversation,
    deleteConversation,
    selectConversation,
    updateConversationByConversationId,
  };
}