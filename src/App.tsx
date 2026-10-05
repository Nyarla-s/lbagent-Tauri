import { useState } from 'react';
import { ThemeProvider } from '@lobehub/ui';
import { ChatItem, ChatInputArea } from '@lobehub/ui/chat';

import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";

function App() {
    const [inputValue, setInputValue] = useState('');

    const mockMessages = [
        {
            id: '1',
            content: '你好！我是 AI 助手。这是修复布局后的 ChatItem。',
            role: 'assistant',
        },
        {
            id: '2',
            content: '太棒了！现在我终于能看到消息列表和左侧卡片了！',
            role: 'user',
        },
    ];

    return (
        <ThemeProvider themeMode="dark">
            {/* 1. 最外层容器：强制 h-screen 和 overflow-hidden，防止页面出现双滚动条 */}
            <div className="h-screen w-full flex p-6 gap-6 bg-zinc-950 text-zinc-100 overflow-hidden">

                {/* ================= 左侧：shadcn/ui 控制区 ================= */}
                <div className="w-1/3 flex flex-col gap-4">
                    <Card className="bg-zinc-900 border-zinc-800 h-full">
                        <CardHeader>
                            <CardTitle className="text-zinc-100">系统设置 (shadcn)</CardTitle>
                        </CardHeader>
                        <CardContent className="flex flex-col gap-3">
                            <p className="text-sm text-zinc-400">
                                左侧卡片现在应该能正常显示了。
                            </p>
                            <Button>保存配置</Button>
                            <Button variant="outline" className="border-zinc-700 text-zinc-200 hover:bg-zinc-800">
                                取消
                            </Button>
                        </CardContent>
                    </Card>
                </div>

                {/* ================= 右侧：@lobehub/ui 对话区 ================= */}
                <div className="flex-1 flex flex-col bg-zinc-900 rounded-lg border border-zinc-800 overflow-hidden">

                    {/* 2. 消息列表区：🔥 核心修复：加上 min-h-0 防止 Flex 布局塌陷！ */}
                    {/* 我加了一个 bg-blue-900/20 (淡蓝色背景) 帮你确认这个区域是否撑开了 */}
                    <div className="flex-1 min-h-0 overflow-y-auto p-4 space-y-4 bg-blue-900/20">
                        {mockMessages.map((msg) => (
                            <ChatItem
                                key={msg.id}
                                placement={msg.role === 'user' ? 'right' : 'left'}
                                avatar={{
                                    avatar: msg.role === 'user' ? '🧑' : '🤖',
                                }}
                                content={msg.content}
                                // 强制给文字加上白色，防止在暗色模式下“隐形”
                                className="text-white"
                            />
                        ))}
                    </div>

                    {/* 3. 底部输入框区 */}
                    <div className="p-4 border-t border-zinc-800 bg-zinc-950">
                        <ChatInputArea
                            value={inputValue}
                            onChange={(e) => setInputValue(e.target.value)}
                            onSend={() => {
                                if (!inputValue.trim()) return;
                                alert(`准备发送给 Rust 后端: ${inputValue}`);
                                setInputValue('');
                            }}
                            placeholder="输入消息，按 Enter 发送..."
                        />
                    </div>
                </div>

            </div>
        </ThemeProvider>
    );
}

export default App;
