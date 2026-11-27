/**
 * Provider 新增/编辑弹窗组件
 * 用于新增或编辑 AI 提供商配置
 */
import { useState, useEffect } from 'react';
import {
  Dialog,
  DialogContent,
  DialogHeader,
  DialogTitle,
  DialogFooter,
} from '@/components/ui/dialog';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { addUpdateLLMProvider } from '@/api/ai';
import type { LLMConfigIn } from '@/types/chat';

interface ProviderDialogProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  initialProvider?: {
    provider: string;
    apiKey: string;
    baseUrl: string;
  } | null; // 编辑时传入，新增时不传
  onSaveSuccess: () => void; // 保存成功后回调（用于刷新列表）
}

export function ProviderDialog({
  open,
  onOpenChange,
  initialProvider,
  onSaveSuccess,
}: ProviderDialogProps) {
  const [provider, setProvider] = useState('');
  const [apiKey, setApiKey] = useState('');
  const [baseUrl, setBaseUrl] = useState('');
  const [modelListUrl, setModelListUrl] = useState('');
  const [completionsUrl, setCompletionsUrl] = useState('');
  const [saving, setSaving] = useState(false);
  const [testing, setTesting] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [testResult, setTestResult] = useState<string | null>(null);

  // 检查表单是否完整（所有字段都填写）
  const isFormValid = provider.trim() !== '' && apiKey.trim() !== '' && baseUrl.trim() !== '';

  // 弹窗打开时初始化表单数据
  useEffect(() => {
    if (open) {
      if (initialProvider) {
        setProvider(initialProvider.provider);
        setApiKey(initialProvider.apiKey);
        setBaseUrl(initialProvider.baseUrl);
        setModelListUrl((initialProvider as any).modelListUrl || '');
        setCompletionsUrl((initialProvider as any).completionsUrl || '');
      } else {
        setProvider('');
        setApiKey('');
        setBaseUrl('');
        setModelListUrl('');
        setCompletionsUrl('');
      }
      setError(null);
    }
  }, [open, initialProvider]);

  const handleCancel = () => {
    setTestResult(null);
    setError(null);
    onOpenChange(false);
  };

  const handleTest = async () => {
    if (!baseUrl.trim() || !apiKey.trim()) {
      setError('请填写 Base URL 和 API Key');
      return;
    }

    setTesting(true);
    setTestResult(null);
    setError(null);

    try {
      // 构造测试 URL：baseUrl 拼接 modelListUrl
      const path = modelListUrl.trim() || '/models';
      // 确保 baseUrl 和 path 之间只有一个斜杠
      const base = baseUrl.trim().replace(/\/+$/, '');
      const normalizedPath = path.startsWith('/') ? path : `/${path}`;
      const testUrl = `${base}${normalizedPath}`;
      
      // 发送测试请求
      const response = await fetch(testUrl, {
        method: 'GET',
        headers: {
          'Accept': 'application/json',
          'Authorization': `Bearer ${apiKey.trim()}`
        }
      });

      if (response.ok) {
        const data = await response.json();
        setTestResult(`✅ 连接成功！获取到 ${data.data?.length || 0} 个模型`);
      } else {
        const errorText = await response.text();
        setError(`❌ 测试失败 (${response.status}): ${errorText}`);
      }
    } catch (err) {
      setError(`❌ 请求失败: ${err instanceof Error ? err.message : String(err)}`);
    } finally {
      setTesting(false);
    }
  };

  const handleConfirm = async () => {
    if (!isFormValid) return;

    setSaving(true);
    setError(null);

    try {
      const config: LLMConfigIn = {
        providerName: provider.trim(),
        apiKey: apiKey.trim(),
        baseUrl: baseUrl.trim(),
        modelsListFetchUrl: modelListUrl.trim() || undefined,
        completionsUrl: completionsUrl.trim() || undefined,
      };

      await addUpdateLLMProvider(config);
      setTestResult(null);
      setError(null);
      onSaveSuccess();
      onOpenChange(false);
    } catch (err) {
      // 处理 ErrorResponse 对象
      if (err && typeof err === 'object' && 'message' in err) {
        setError((err as { message: string }).message);
      } else if (err instanceof Error) {
        setError(err.message);
      } else {
        setError(String(err));
      }
    } finally {
      setSaving(false);
    }
  };

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-[500px] max-h-[90vh] flex flex-col">
        <DialogHeader>
          <DialogTitle>{initialProvider ? '编辑提供商' : '新增提供商'}</DialogTitle>
        </DialogHeader>

        <div className="space-y-4 py-4 overflow-y-auto flex-1">
          {/* 供应商 */}
          <div className="space-y-2">
            <label className="text-sm font-medium">供应商 <span className="text-destructive">*</span></label>
            <Input
              value={provider}
              onChange={(e) => setProvider(e.target.value)}
              placeholder="输入供应商名称，如 openai、anthropic"
              disabled={saving || !!initialProvider}
            />
          </div>

          {/* API Key */}
          <div className="space-y-2">
            <label className="text-sm font-medium">API Key <span className="text-destructive">*</span></label>
            <Input
              type="password"
              value={apiKey}
              onChange={(e) => setApiKey(e.target.value)}
              placeholder="输入 API Key"
              disabled={saving}
            />
          </div>

          {/* Base URL */}
          <div className="space-y-2">
            <label className="text-sm font-medium">Base URL <span className="text-destructive">*</span></label>
            <Input
              value={baseUrl}
              onChange={(e) => setBaseUrl(e.target.value)}
              placeholder="输入 Base URL，如 https://api.openai.com/v1"
              disabled={saving}
            />
          </div>

          {/* Model List URL (可选) */}
          <div className="space-y-2">
            <label className="text-sm font-medium">Model List URL <span className="text-muted-foreground">(可选)</span></label>
            <Input
              value={modelListUrl}
              onChange={(e) => setModelListUrl(e.target.value)}
              placeholder="输入模型列表路径，如 /models"
              disabled={saving}
            />
            <p className="text-xs text-muted-foreground">
              用于获取可用模型列表的 API 路径，将与 Base URL 拼接使用
            </p>
          </div>

          {/* Completions URL (可选) */}
          <div className="space-y-2">
            <label className="text-sm font-medium">Completions URL <span className="text-muted-foreground">(可选)</span></label>
            <Input
              value={completionsUrl}
              onChange={(e) => setCompletionsUrl(e.target.value)}
              placeholder="输入补全接口路径，如 /chat/completions"
              disabled={saving}
            />
            <p className="text-xs text-muted-foreground">
              用于对话补全的 API 路径
            </p>
          </div>

          {/* 测试结果 */}
          {testResult && (
            <div className="p-3 rounded-md bg-green-50 dark:bg-green-950/20 border border-green-200 dark:border-green-900">
              <p className="text-sm text-green-700 dark:text-green-400">{testResult}</p>
            </div>
          )}

          {/* 错误提示 */}
          {error && (
            <div className="p-3 rounded-md bg-red-50 dark:bg-red-950/20 border border-red-200 dark:border-red-900">
              <p className="text-sm text-red-700 dark:text-red-400">{error}</p>
            </div>
          )}
        </div>

        <DialogFooter>
          <Button
            variant="outline"
            onClick={handleTest}
            disabled={testing || !baseUrl.trim() || !apiKey.trim()}
          >
            {testing ? '测试中...' : '测试连接'}
          </Button>
          <Button
            variant="outline"
            onClick={handleCancel}
            disabled={saving}
          >
            取消
          </Button>
          <Button
            onClick={handleConfirm}
            disabled={saving || !isFormValid}
          >
            {saving ? '保存中...' : '确认'}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}