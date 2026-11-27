/**
 * Prompt 编辑弹窗组件
 * 用于新增或编辑系统提示词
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
import { Textarea } from '@/components/ui/textarea';
import { addOrUpdatePrompt } from '@/api/ai';
import type { Prompt } from '@/types/chat';

interface PromptDialogProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  initialPrompt?: Prompt | null; // 编辑时传入，新增时不传
  onSaveSuccess: () => void; // 保存成功后回调（用于刷新列表）
}

export function PromptDialog({
  open,
  onOpenChange,
  initialPrompt,
  onSaveSuccess,
}: PromptDialogProps) {
  const [name, setName] = useState('');
  const [summary, setSummary] = useState('');
  const [content, setContent] = useState('');
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  // 检查表单是否完整（所有字段都填写）
  const isFormValid = name.trim() !== '' && summary.trim() !== '' && content.trim() !== '';

  // 弹窗打开时初始化表单数据
  useEffect(() => {
    if (open) {
      if (initialPrompt) {
        setName(initialPrompt.name);
        setSummary(initialPrompt.summary);
        setContent(initialPrompt.content);
      } else {
        setName('');
        setSummary('');
        setContent('');
      }
      setError(null);
    }
  }, [open, initialPrompt]);

  const handleCancel = () => {
    onOpenChange(false);
  };

  const handleConfirm = async () => {
    if (!isFormValid) return;

    setSaving(true);
    setError(null);

    try {
      const prompt: Prompt = {
        id: initialPrompt?.id ?? null,
        name: name.trim(),
        summary: summary.trim(),
        content: content.trim(),
      };

      await addOrUpdatePrompt(prompt);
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
      <DialogContent className="sm:max-w-[500px]">
        <DialogHeader>
          <DialogTitle>{initialPrompt ? '编辑提示词' : '新增提示词'}</DialogTitle>
        </DialogHeader>

        <div className="space-y-4 py-4">
          {/* 名字 */}
          <div className="space-y-2">
            <label className="text-sm font-medium">名字 <span className="text-destructive">*</span></label>
            <Input
              value={name}
              onChange={(e) => setName(e.target.value)}
              placeholder="输入提示词名称"
              disabled={saving}
            />
          </div>

          {/* 描述 */}
          <div className="space-y-2">
            <label className="text-sm font-medium">描述 <span className="text-destructive">*</span></label>
            <Input
              value={summary}
              onChange={(e) => setSummary(e.target.value)}
              placeholder="输入提示词描述"
              disabled={saving}
            />
          </div>

          {/* 提示词内容 */}
          <div className="space-y-2">
            <label className="text-sm font-medium">提示词内容 <span className="text-destructive">*</span></label>
            <Textarea
              value={content}
              onChange={(e) => setContent(e.target.value)}
              placeholder="输入提示词内容"
              rows={6}
              disabled={saving}
            />
          </div>

          {/* 错误提示 */}
          {error && (
            <p className="text-sm text-destructive">{error}</p>
          )}
        </div>

        <DialogFooter>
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