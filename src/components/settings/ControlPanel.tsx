/**
 * 控制面板组件
 * 左侧控制面板区域
 */
import { useState } from 'react';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Combobox } from '@/components/ui/combobox';
import { useAuth } from '@/hooks/control';
import { useTheme } from '@/hooks/useTheme';
import { useAIConfig } from '@/hooks/useAIConfig';
import { useConversation } from '@/hooks/useConversation';
import { useChat } from '@/hooks/useChat';
import { deletePrompt } from '@/api/ai';
import { Sun, Moon, RefreshCw, Plus, Pencil, Trash2 } from 'lucide-react';
import { PromptDialog } from './PromptDialog';
import { ProviderDialog } from './ProviderDialog';

interface ControlPanelProps {
  aiConfig: ReturnType<typeof useAIConfig>;
  conversation: ReturnType<typeof useConversation>;
  chat: ReturnType<typeof useChat>;
}

export function ControlPanel({ aiConfig, conversation, chat }: ControlPanelProps) {
  // @ts-ignore
  const { login, logout, loading, error, isAuthenticated } = useAuth();
  const { themeMode, toggleTheme } = useTheme();
  const {
    providers,
    models,
    prompts,
    selectedProvider,
    selectedModel,
    selectedPrompt,
    loadingProviders,
    loadingModels,
    loadingPrompts,
    changeProvider,
    changeModel,
    changePrompt,
    refreshModels,
    refreshPrompts,
    refreshProviders,
    switchConversation,
  } = aiConfig;

  const {
    conversations,
    selectedConversationId,
    addConversation,
    deleteConversation,
    selectConversation,
  } = conversation;

  // 弹窗状态
  const [promptDialogOpen, setPromptDialogOpen] = useState(false);
  const [editingPrompt, setEditingPrompt] = useState<import('@/types/chat').Prompt | null>(null);
  const [providerDialogOpen, setProviderDialogOpen] = useState(false);
  const [editingProvider, setEditingProvider] = useState<{ provider: string; apiKey: string; baseUrl: string } | null>(null);

  const handleAddPrompt = () => {
    setEditingPrompt(null);
    setPromptDialogOpen(true);
  };

  const handleEditPrompt = () => {
    if (selectedPrompt) {
      setEditingPrompt(selectedPrompt);
      setPromptDialogOpen(true);
    }
  };

  const handleAddProvider = () => {
    setEditingProvider(null);
    setProviderDialogOpen(true);
  };

  const handleEditProvider = () => {
    if (selectedProvider) {
      // TODO: 从后端获取 provider 的详细信息（apiKey, baseUrl）
      // 目前使用模拟数据
      setEditingProvider({
        provider: selectedProvider,
        apiKey: '',
        baseUrl: '',
      });
      setProviderDialogOpen(true);
    }
  };

  const handleDeletePrompt = async () => {
    if (!selectedPrompt) {
      console.warn('没有选中的提示词，无法删除');
      return;
    }
    
    try {
      await deletePrompt(selectedPrompt);
      console.log('删除成功');
      // 刷新 prompt 列表，refreshPrompts 会自动处理：
      // 1. 获取新的 prompt 列表
      // 2. 如果当前选中的 prompt 不在新列表中，自动切换到第一个
      await refreshPrompts();
    } catch (err) {
      console.error('删除失败:', err);
    }
  };
// @ts-ignore
  const handleLogin = async () => {
    try {
      await login();
      console.log('登录成功');
    } catch (err) {
      console.error('登录失败:', err);
    }
  };
// @ts-ignore
  const handleLogout = () => {
    logout();
    console.log('已登出');
  };

  return (
    <div className="w-80 flex-shrink-0 flex flex-col gap-4 h-full">
      {/* 会话列表 */}
      <Card className={`${themeMode === 'light' ? 'bg-card shadow-lg' : 'bg-secondary/50'} border-border transition-shadow flex-1 min-h-0 flex flex-col`}>
        <CardHeader className="flex flex-row items-center justify-between pb-2">
          <CardTitle className="text-card-foreground">会话列表</CardTitle>
          <Button
            variant="ghost"
            size="sm"
            className="h-7 w-7 p-0"
            onClick={() => {
              // 创建新对话
              const conversationId = `conv-${Date.now()}-${Math.random().toString(36).substring(2, 9)}`;
              const newConversation = {
                id: null,
                conversationId,
                name: '新对话',
                createdAt: new Date().toISOString(),
              };
              addConversation(newConversation);
              chat.clearMessages(conversationId);
              switchConversation(conversationId);
            }}
            title="新增对话"
          >
            <Plus className="h-4 w-4" />
          </Button>
        </CardHeader>
        <CardContent className="flex-1 min-h-0 overflow-y-auto">
          {conversations.length > 0 ? (
            <div className="space-y-1">
              {conversations.map((conv) => (
                <div
                  key={conv.conversationId}
                  className={`flex items-center justify-between px-3 py-2 text-sm rounded cursor-pointer transition-colors ${
                    selectedConversationId === conv.conversationId
                      ? 'bg-accent text-accent-foreground'
                      : 'text-foreground hover:bg-accent/50'
                  }`}
                  onClick={() => {
                    selectConversation(conv.conversationId);
                    chat.loadMessages(conv.conversationId);
                    switchConversation(conv.conversationId);
                  }}
                >
                  <span className="truncate flex-1">{conv.name}</span>
                  <Button
                    variant="ghost"
                    size="sm"
                    className="h-6 w-6 p-0 ml-2 flex-shrink-0 text-destructive hover:text-destructive hover:bg-destructive/10"
                    onClick={async (e) => {
                      e.stopPropagation();
                      const { wasSelected, nextConversationId } = await deleteConversation(conv.conversationId);
                      // 如果删除的是当前选中项，清空消息并加载下一条的消息
                      if (wasSelected && nextConversationId) {
                        chat.clearMessages(nextConversationId);
                        chat.loadMessages(nextConversationId);
                        switchConversation(nextConversationId);
                      } else if (wasSelected) {
                        // 删除的是当前选中项且没有剩余对话，清空消息
                        chat.clearMessages();
                      }
                    }}
                    title="删除会话"
                  >
                    <Trash2 className="h-3.5 w-3.5" />
                  </Button>
                </div>
              ))}
            </div>
          ) : (
            <div className="text-sm text-muted-foreground text-center py-4">
              暂无会话
            </div>
          )}
        </CardContent>
      </Card>

      <Card className={`${themeMode === 'light' ? 'bg-card shadow-lg' : 'bg-secondary/50'} border-border flex flex-col transition-shadow flex-shrink-0`}>
          <br></br>
          <CardContent className="flex flex-col gap-4">
              {/* AI 提供商选择器 */}
              <div className="space-y-2">
                <div className="flex items-center justify-between">
                  <label className="text-sm font-medium text-foreground">AI 提供商</label>
                  <div className="flex gap-1">
                    <Button
                      variant="ghost"
                      size="sm"
                      className="h-6 w-6 p-0"
                      onClick={handleAddProvider}
                      title="新增提供商"
                    >
                      <Plus className="h-3.5 w-3.5" />
                    </Button>
                    <Button
                      variant="ghost"
                      size="sm"
                      className="h-6 w-6 p-0"
                      onClick={handleEditProvider}
                      disabled={!selectedProvider}
                      title="修改提供商"
                    >
                      <Pencil className="h-3.5 w-3.5" />
                    </Button>
                  </div>
                </div>
                <Select
                  value={selectedProvider}
                  onValueChange={changeProvider}
                  disabled={loadingProviders}
                >
                  <SelectTrigger className="w-full">
                    <SelectValue placeholder={loadingProviders ? "加载中..." : "选择提供商"} />
                  </SelectTrigger>
                  <SelectContent>
                    {providers.map((provider) => (
                      <SelectItem key={provider} value={provider}>
                        {provider}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
              </div>

              {/* 模型选择器 + 刷新按钮 */}
              <div className="space-y-2">
                <div className="flex items-center justify-between">
                  <label className="text-sm font-medium text-foreground">模型</label>
                  <Button
                    variant="ghost"
                    size="sm"
                    className="h-6 w-6 p-0"
                    onClick={refreshModels}
                    disabled={loadingModels || !selectedProvider}
                    title="刷新模型列表"
                  >
                    <RefreshCw className={`h-3.5 w-3.5 ${loadingModels ? 'animate-spin' : ''}`} />
                  </Button>
                </div>
                <Combobox
                  options={models}
                  value={selectedModel}
                  onChange={changeModel}
                  placeholder={loadingModels ? "加载中..." : "选择模型"}
                  searchPlaceholder="搜索模型..."
                  emptyText="未找到匹配的模型"
                  disabled={loadingModels || models.length === 0}
                />
              </div>

              {/* Prompt 选择器 */}
              <div className="space-y-2">
                <div className="flex items-center justify-between">
                  <label className="text-sm font-medium text-foreground">系统提示词</label>
                  <div className="flex gap-1">
                    <Button
                      variant="ghost"
                      size="sm"
                      className="h-6 w-6 p-0 text-destructive hover:text-destructive hover:bg-destructive/10"
                      onClick={handleDeletePrompt}
                      disabled={!selectedPrompt}
                      title="删除提示词"
                    >
                      <Trash2 className="h-3.5 w-3.5" />
                    </Button>
                    <Button
                      variant="ghost"
                      size="sm"
                      className="h-6 w-6 p-0"
                      onClick={handleAddPrompt}
                      title="新增提示词"
                    >
                      <Plus className="h-3.5 w-3.5" />
                    </Button>
                    <Button
                      variant="ghost"
                      size="sm"
                      className="h-6 w-6 p-0"
                      onClick={handleEditPrompt}
                      disabled={!selectedPrompt}
                      title="编辑提示词"
                    >
                      <Pencil className="h-3.5 w-3.5" />
                    </Button>
                    <Button
                      variant="ghost"
                      size="sm"
                      className="h-6 w-6 p-0"
                      onClick={refreshPrompts}
                      disabled={loadingPrompts}
                      title="刷新提示词列表"
                    >
                      <RefreshCw className={`h-3.5 w-3.5 ${loadingPrompts ? 'animate-spin' : ''}`} />
                    </Button>
                  </div>
                </div>
                <Combobox
                  options={prompts.map(p => p.name)}
                  value={selectedPrompt?.name ?? ''}
                  onChange={(name) => {
                    const prompt = prompts.find(p => p.name === name);
                    if (prompt) changePrompt(prompt);
                  }}
                  placeholder={loadingPrompts ? "加载中..." : "选择提示词"}
                  searchPlaceholder="搜索提示词..."
                  emptyText="未找到匹配的提示词"
                  disabled={loadingPrompts || prompts.length === 0}
                />
              </div>

              {error && (
                  <p className="text-sm text-destructive">
                      错误: {error}
                  </p>
              )}

              {/* 底部按钮区域 */}
              <div className="mt-auto flex gap-2">
                  <Button
                      variant="outline"
                      className="flex-1 border-border text-foreground hover:bg-accent flex items-center justify-center gap-2"
                      onClick={toggleTheme}
                  >
                      {themeMode === 'dark' ? (
                          <>
                              <Sun className="w-4 h-4"/>
                              日间模式
                          </>
                      ) : (
                          <>
                              <Moon className="w-4 h-4"/>
                              夜间模式
                          </>
                      )}
                  </Button>
                  {/*{isAuthenticated ? (*/}
                  {/*    <Button*/}
                  {/*        variant="outline"*/}
                  {/*        className="flex-1 border-border text-foreground hover:bg-accent"*/}
                  {/*        onClick={handleLogout}*/}
                  {/*        disabled={loading}*/}
                  {/*    >*/}
                  {/*        {loading ? '处理中...' : '登出'}*/}
                  {/*    </Button>*/}
                  {/*) : (*/}
                  {/*    <Button*/}
                  {/*        className="flex-1"*/}
                  {/*        onClick={handleLogin}*/}
                  {/*        disabled={loading}*/}
                  {/*    >*/}
                  {/*        {loading ? '登录中...' : '登录'}*/}
                  {/*    </Button>*/}
                  {/*)}*/}
              </div>
          </CardContent>
      </Card>

      {/* Prompt 编辑弹窗 */}
      <PromptDialog
        open={promptDialogOpen}
        onOpenChange={setPromptDialogOpen}
        initialPrompt={editingPrompt}
        onSaveSuccess={refreshPrompts}
      />

      {/* Provider 编辑弹窗 */}
      <ProviderDialog
        open={providerDialogOpen}
        onOpenChange={setProviderDialogOpen}
        initialProvider={editingProvider}
        onSaveSuccess={refreshProviders}
      />
    </div>
  );
}

