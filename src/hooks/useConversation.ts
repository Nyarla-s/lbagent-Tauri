/**
 * 会话管理 Hook
 * 封装会话列表的状态管理和业务逻辑
 */
import { useState, useCallback, useEffect } from 'react';
import { getAllConversions, deleteConversions } from '@/api/ai';
import type { ConversationResp } from '@/types/chat';

export function useConversation() {
  const [conversations, setConversations] = useState<ConversationResp[]>([]);
  const [selectedConversationId, setSelectedConversationId] = useState<string | null>(null);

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
    setSelectedConversationId(conversation.conversationId);
  }, []);

  // 删除会话（通过 conversationId 查找真实 id）
  // 返回：{ wasSelected: boolean, nextConversationId: string | null }
  const deleteConversation = useCallback(async (conversationId: string): Promise<{ wasSelected: boolean; nextConversationId: string | null }> => {
    try {
      // 找到对应的真实 id
      const target = conversations.find(conv => conv.conversationId === conversationId);
      if (target && target.id !== null) {
        await deleteConversions([target.id]);
      }
      
      const wasSelected = selectedConversationId === conversationId;
      
      // 从列表中移除当前项，获取剩余列表
      const remainingConversations = conversations.filter(conv => conv.conversationId !== conversationId);
      
      // 如果删除的是当前选中项，选中第一条（如果有的话）
      let nextConversationId: string | null = null;
      if (wasSelected && remainingConversations.length > 0) {
        nextConversationId = remainingConversations[0].conversationId;
        setSelectedConversationId(nextConversationId);
      } else if (wasSelected) {
        setSelectedConversationId(null);
      }
      
      await loadConversations();
      
      return { wasSelected, nextConversationId };
    } catch (err) {
      console.error('Failed to delete conversation:', err);
      return { wasSelected: false, nextConversationId: null };
    }
  }, [selectedConversationId, conversations, loadConversations]);

  // 选中会话（通过 conversationId）
  const selectConversation = useCallback((conversationId: string | null) => {
    setSelectedConversationId(conversationId);
  }, []);

  // 根据 conversationId 字符串更新会话的 id 和 name
  const updateConversationByConversationId = useCallback((conversationIdStr: string, newId: number, newName: string) => {
    setConversations(prev => {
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