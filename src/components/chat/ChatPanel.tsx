/**
 * 聊天面板组件
 * 包含消息列表和输入区域
 */
import { useEffect, useRef } from 'react';
import { ChatItem, ChatInputAreaInner } from '@lobehub/ui/chat';
import { useChat } from '@/hooks/useChat';
import { useTheme } from '@/hooks/useTheme';
import { useAIConfig } from '@/hooks/useAIConfig';

interface ChatPanelProps {
  aiConfig: ReturnType<typeof useAIConfig>;
}

export function ChatPanel({ aiConfig }: ChatPanelProps) {
  const { messages, inputValue, setInputValue, send, loading } = useChat();
  const { themeMode } = useTheme();
  const { currentConfig, selectedPrompt } = aiConfig;
  
  // 自动滚动相关
  const messagesEndRef = useRef<HTMLDivElement>(null);
  const messagesContainerRef = useRef<HTMLDivElement>(null);

  // 监听消息变化，自动滚动到底部
  useEffect(() => {
    if (messagesEndRef.current) {
      messagesEndRef.current.scrollIntoView({ behavior: 'smooth' });
    }
  }, [messages, loading]);

  const handleSend = async () => {
    await send(
      currentConfig.provider,
      currentConfig.model,
      currentConfig.sysPrompt,
      selectedPrompt?.id ?? null
    );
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
      </div>
    </div>
  );
}
