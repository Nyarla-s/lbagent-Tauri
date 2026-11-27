import { ChatPanel } from '@/components/chat/ChatPanel';
import { ControlPanel } from '@/components/settings/ControlPanel.tsx';
import { useAIConfig } from '@/hooks/useAIConfig';
import { useConversation } from '@/hooks/useConversation';
import { useChat } from '@/hooks/useChat';

function App() {
  const aiConfig = useAIConfig();
  const conversation = useConversation();
  const chat = useChat();

  return (
    <div className="h-screen w-full flex p-6 gap-6 bg-background text-foreground overflow-hidden">
      {/* 左侧：设置面板 */}
      <ControlPanel aiConfig={aiConfig} conversation={conversation} chat={chat} />

      {/* 右侧：聊天面板 */}
      <ChatPanel aiConfig={aiConfig} conversation={conversation} chat={chat} />
    </div>
  );
}

export default App;
