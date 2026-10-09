/**
 * 聊天面板组件
 * 包含消息列表和输入区域
 */
import { ChatItem, ChatInputAreaInner } from '@lobehub/ui/chat';
import { useChat } from '@/hooks/useChat';
import { useTheme } from '@/hooks/useTheme';

export function ChatPanel() {
  const { messages, inputValue, setInputValue, send, loading } = useChat();
  const { themeMode } = useTheme();

  return (
    <div className={`flex-1 flex flex-col bg-card rounded-lg border border-border overflow-hidden transition-shadow ${
      themeMode === 'light' ? 'shadow-lg' : ''
    }`}>
      {/* 消息列表区 */}
      <div className="flex-1 min-h-0 overflow-y-auto p-4 space-y-4 bg-secondary/30">
        {messages.length === 0 && (
          <div className="flex items-center justify-center h-full text-muted-foreground text-sm">
            开始对话吧 👋
          </div>
        )}
        {messages.map((msg) => (
          <ChatItem
            key={msg.id}
            placement={msg.role === 'user' ? 'right' : 'left'}
            avatar={{
              avatar: msg.role === 'user' ? '🧑' : '🤖',
            }}
            message={msg.content}
            className={`text-foreground ${themeMode === 'light' ? 'chat-item-light' : ''}`}
            loading={msg.id.startsWith('error-') ? false : loading && msg === messages[messages.length - 1] && msg.role === 'assistant'}
          />
        ))}
      </div>

      {/* 底部输入框区 */}
      <div className="p-4 border-t border-border bg-accent">
        <ChatInputAreaInner
          value={inputValue}
          onInput={(value) => setInputValue(value)}
          onSend={send}
          placeholder="输入消息，按 Enter 发送..."
          autoSize={{ minRows: 2, maxRows: 4 }}
        />
      </div>
    </div>
  );
}
