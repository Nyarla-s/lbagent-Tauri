import { ChatPanel } from '@/components/chat/ChatPanel';
import { ControlPanel } from '@/components/settings/ControlPanel.tsx';
import { useAIConfig } from '@/hooks/useAIConfig';

function App() {
  const aiConfig = useAIConfig();

  return (
    <div className="h-screen w-full flex p-6 gap-6 bg-background text-foreground overflow-hidden">
      {/* 左侧：设置面板 */}
      <ControlPanel aiConfig={aiConfig} />

      {/* 右侧：聊天面板 */}
      <ChatPanel aiConfig={aiConfig} />
    </div>
  );
}

export default App;
