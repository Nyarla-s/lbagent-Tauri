/**
 * 聊天面板组件
 * 包含消息列表和输入区域
 */
import { useEffect, useRef, useState } from 'react';
import { ChatItem, ChatInputAreaInner } from '@lobehub/ui/chat';
import { useTheme } from '@/hooks/useTheme';
import { useAIConfig } from '@/hooks/useAIConfig';
import { useConversation } from '@/hooks/useConversation';
import { useChat } from '@/hooks/useChat';
import { cancelCurrentChat } from '@/api/ai';
import type { ConversationResp } from '@/types/chat';
import {
  Dialog,
  DialogContent,
  DialogHeader,
  DialogTitle,
  DialogDescription,
  DialogFooter,
} from '@/components/ui/dialog';
import { Button } from '@/components/ui/button';

interface ChatPanelProps {
  aiConfig: ReturnType<typeof useAIConfig>;
  conversation: ReturnType<typeof useConversation>;
  chat: ReturnType<typeof useChat>;
}

export function ChatPanel({ aiConfig, conversation, chat }: ChatPanelProps) {
  const { messages, inputValue, setInputValue, send, loading, conversationId } = chat;
  const { themeMode } = useTheme();
  const { currentConfig, selectedPrompt } = aiConfig;
  const { addConversation, updateConversationByConversationId, selectedConversationId, conversations } = conversation;
  
  // 跟踪是否已添加当前对话到列表
  const [hasAddedToList, setHasAddedToList] = useState(false);

  // 控制 prompt 警告弹窗
  const [showPromptWarning, setShowPromptWarning] = useState(false);

  // 模式选择：对话 / 工具调用（二选一）
  const [mode, setMode] = useState<'chat' | 'tool'>('chat');
  
  // 自动滚动相关
  const messagesEndRef = useRef<HTMLDivElement>(null);
  const messagesContainerRef = useRef<HTMLDivElement>(null);

  // 监听消息变化，自动滚动到底部
  useEffect(() => {
    if (messagesEndRef.current) {
      messagesEndRef.current.scrollIntoView({ behavior: 'smooth' });
    }
  }, [messages, loading]);

  // 监听消息变化，如果是第一条消息且没有选中会话，添加到会话列表
  useEffect(() => {
    // 如果已经有选中的会话，不创建新对话项
    if (selectedConversationId !== null) {
      return;
    }
    
    // 当有用户消息且还未添加到列表时
    if (messages.length > 0 && !hasAddedToList) {
      const hasUserMessage = messages.some(msg => msg.role === 'user');
      if (hasUserMessage) {
        // 创建新对话项
        const newConversation: ConversationResp = {
          id: null, // 初始为 null，后端返回后才有值
          conversationId: conversationId,
          name: '新对话',
          createdAt: new Date().toISOString(),
        };
        addConversation(newConversation);
        setHasAddedToList(true);
      }
    }
  }, [messages, hasAddedToList, conversationId, addConversation, selectedConversationId]);

  // 当 conversationId 变化时（新对话），重置状态
  useEffect(() => {
    setHasAddedToList(false);
  }, [conversationId]);

  const handleSend = async () => {
    // 检查是否已选择 prompt
    if (!selectedPrompt || selectedPrompt.id === null) {
      setShowPromptWarning(true);
      return;
    }

    // 根据 conversationId 查找对话列表中对应项的 id
    const currentConversation = conversations.find(
      c => c.conversationId === conversationId
    );

    const backMessage = await send(
      currentConfig.provider,
      currentConfig.model,
      currentConfig.sysPrompt,
      selectedPrompt.id,
      currentConversation?.id ?? null
    );

    // 如果后端返回了 conversation 信息，更新当前会话的 id 和 name
    if (backMessage?.conversation) {
      const { id, name, conversationId } = backMessage.conversation;
      if (id !== null) {
        updateConversationByConversationId(conversationId, id, name);
      }
    }
  };

  // 取消当前聊天
  const handleCancel = async () => {
    if (!selectedConversationId) {
      console.warn('没有选中的会话，无法取消');
      return;
    }
    try {
      const result = await cancelCurrentChat(selectedConversationId);
      console.log('取消成功:', result);
    } catch (err) {
      console.error('取消失败:', err);
    }
  };

  return (
    <div className={`flex-1 flex flex-col bg-card rounded-lg border border-border overflow-hidden transition-shadow ${
      themeMode === 'light' ? 'shadow-lg' : ''
    }`}>
      {/* 消息列表区 */}
      <div ref={messagesContainerRef} className="flex-1 min-h-0 overflow-y-auto p-4 space-y-4 bg-secondary/30">
        {messages.length === 0 && (
          <div className="flex items-center justify-center h-full text-muted-foreground text-sm">
            开始对话吧 👋
          </div>
        )}
        {messages.map((msg) => {
          // 判断是否是 loading 消息（最后一条 assistant 消息且内容为空）
          const isLoadingMessage = loading && 
            msg.role === 'assistant' && 
            msg.id.startsWith('loading-');
          
          return (
            <ChatItem
              key={msg.id}
              placement={msg.role === 'user' ? 'right' : 'left'}
              avatar={{
                avatar: msg.role === 'user' ? '🧑' : '🤖',
              }}
              message={msg.content}
              className={`text-foreground ${themeMode === 'light' ? 'chat-item-light' : ''}`}
              loading={isLoadingMessage}
            />
          );
        })}
        {/* 滚动锚点 */}
        <div ref={messagesEndRef} />
      </div>

      {/* 底部输入框区 */}
      <div className="p-4 border-t border-border bg-accent">
        <ChatInputAreaInner
          value={inputValue}
          onInput={(value) => setInputValue(value)}
          onSend={handleSend}
          placeholder="输入消息，按 Enter 发送..."
          autoSize={{ minRows: 2, maxRows: 4 }}
          disabled={loading}
        />
        
        {/* 操作按钮行 */}
        <div className="flex gap-2 mt-3">
          <button
            onClick={() => setMode('chat')}
            className={`px-3 py-1 rounded-md text-xs font-medium transition-colors ${
              mode === 'chat'
                ? 'bg-primary text-primary-foreground'
                : 'bg-secondary/50 text-muted-foreground hover:bg-secondary'
            }`}
          >
            对话
          </button>
          {/*<button*/}
          {/*  onClick={() => setMode('tool')}*/}
          {/*  className={`px-3 py-1 rounded-md text-xs font-medium transition-colors ${*/}
          {/*    mode === 'tool'*/}
          {/*      ? 'bg-primary text-primary-foreground'*/}
          {/*      : 'bg-secondary/50 text-muted-foreground hover:bg-secondary'*/}
          {/*  }`}*/}
          {/*>*/}
          {/*  工具调用*/}
          {/*</button>*/}
          <button
            onClick={handleCancel}
            className="px-3 py-1 bg-destructive text-destructive-foreground rounded-md hover:bg-destructive/90 transition-colors text-xs font-medium"
          >
            取消
          </button>
        </div>
      </div>

      {/* Prompt 警告弹窗 */}
      <Dialog open={showPromptWarning} onOpenChange={setShowPromptWarning}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>提示</DialogTitle>
            <DialogDescription>
              请添加 prompt 后再发送消息。
            </DialogDescription>
          </DialogHeader>
          <DialogFooter>
            <Button onClick={() => setShowPromptWarning(false)}>确定</Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </div>
  );
}
