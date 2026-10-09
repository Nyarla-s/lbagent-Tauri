import { ChatPanel } from '@/components/chat/ChatPanel';
import { ControlPanel } from '@/components/settings/ControlPanel.tsx';

function App() {
  return (
    <div className="h-screen w-full flex p-6 gap-6 bg-background text-foreground overflow-hidden">
      {/* 左侧：设置面板 */}
      <ControlPanel />

      {/* 右侧：聊天面板 */}
      <ChatPanel />
    </div>
  );
}

export default App;
