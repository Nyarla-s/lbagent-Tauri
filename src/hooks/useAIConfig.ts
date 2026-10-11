import { useState, useEffect, useCallback, useRef } from 'react';
import { listAiProviders, listAiModels, getAllPrompts } from '@/api/ai';
import type { Prompt } from '@/types/chat';

export interface AIConfig {
  provider: string;
  model: string;
  sysPrompt: string;
}

export function useAIConfig() {
  // 状态定义
  const [providers, setProviders] = useState<string[]>([]);
  const [models, setModels] = useState<string[]>([]);
  const [selectedProvider, setSelectedProvider] = useState<string>('');
  const [selectedModel, setSelectedModel] = useState<string>('');
  const [loadingProviders, setLoadingProviders] = useState(false);
  const [loadingModels, setLoadingModels] = useState(false);
  const [prompts, setPrompts] = useState<Prompt[]>([]);
  const [selectedPrompt, setSelectedPrompt] = useState<Prompt | null>(null);
  const [loadingPrompts, setLoadingPrompts] = useState(false);
  
  // 缓存：存储每个 provider 对应的 models 列表
  const modelsCacheRef = useRef<Map<string, string[]>>(new Map());

  // 初始化：加载所有 providers
  useEffect(() => {
    const fetchProviders = async () => {
      setLoadingProviders(true);
      try {
        const list = await listAiProviders();
        setProviders(list);
        if (list.length > 0) {
          setSelectedProvider(list[0]);
        }
      } catch (err) {
        console.error('获取 AI 提供商失败:', err);
      } finally {
        setLoadingProviders(false);
      }
    };
    fetchProviders();
  }, []);

  // 初始化：加载所有 prompts
  useEffect(() => {
    const fetchPrompts = async () => {
      setLoadingPrompts(true);
      try {
        const list = await getAllPrompts();
        setPrompts(list);
        if (list.length > 0) {
          setSelectedPrompt(list[0]);
        }
      } catch (err) {
        console.error('获取 Prompt 列表失败:', err);
      } finally {
        setLoadingPrompts(false);
      }
    };
    fetchPrompts();
  }, []);

  // 响应式：provider 变化时加载对应 models（优先使用缓存）
  useEffect(() => {
    if (!selectedProvider) return;
    
    const fetchModels = async () => {
      // 先检查缓存
      const cached = modelsCacheRef.current.get(selectedProvider);
      if (cached) {
        console.log(`使用缓存的 ${selectedProvider} 模型列表`);
        setModels(cached);
        if (cached.length > 0) {
          setSelectedModel(cached[0]);
        } else {
          setSelectedModel('');
        }
        return;
      }
      
      // 缓存未命中，调用 API
      setLoadingModels(true);
      try {
        const list = await listAiModels(selectedProvider);
        // 存入缓存
        modelsCacheRef.current.set(selectedProvider, list);
        setModels(list);
        if (list.length > 0) {
          setSelectedModel(list[0]);
        } else {
          setSelectedModel('');
        }
      } catch (err) {
        console.error('获取模型列表失败:', err);
        setModels([]);
        setSelectedModel('');
      } finally {
        setLoadingModels(false);
      }
    };
    fetchModels();
  }, [selectedProvider]);

  // 便捷方法：切换 provider
  const changeProvider = useCallback((provider: string) => {
    setSelectedProvider(provider);
  }, []);

  // 便捷方法：切换 model
  const changeModel = useCallback((model: string) => {
    setSelectedModel(model);
  }, []);

  // 便捷方法：切换 prompt
  const changePrompt = useCallback((prompt: Prompt) => {
    setSelectedPrompt(prompt);
  }, []);

  // 刷新当前 provider 的模型列表（强制重新请求）
  const refreshModels = useCallback(async () => {
    if (!selectedProvider) return;
    
    // 清除当前 provider 的缓存
    modelsCacheRef.current.delete(selectedProvider);
    
    // 重新请求
    setLoadingModels(true);
    try {
      const list = await listAiModels(selectedProvider);
      // 更新缓存
      modelsCacheRef.current.set(selectedProvider, list);
      setModels(list);
      // 如果当前选中的模型不在新列表中，重置为第一个
      if (list.length > 0) {
        if (!list.includes(selectedModel)) {
          setSelectedModel(list[0]);
        }
      } else {
        setSelectedModel('');
      }
    } catch (err) {
      console.error('刷新模型列表失败:', err);
      setModels([]);
      setSelectedModel('');
    } finally {
      setLoadingModels(false);
    }
  }, [selectedProvider, selectedModel]);

  // 刷新 prompts 列表（强制重新请求）
  const refreshPrompts = useCallback(async () => {
    setLoadingPrompts(true);
    try {
      const list = await getAllPrompts();
      setPrompts(list);
      // 更新当前选中的 prompt 为最新版本
      if (list.length > 0) {
        if (selectedPrompt) {
          const updatedPrompt = list.find(p => p.id === selectedPrompt.id);
          if (updatedPrompt) {
            setSelectedPrompt(updatedPrompt);
          } else {
            setSelectedPrompt(list[0]);
          }
        } else {
          setSelectedPrompt(list[0]);
        }
      } else {
        setSelectedPrompt(null);
      }
    } catch (err) {
      console.error('刷新 Prompt 列表失败:', err);
      setPrompts([]);
      setSelectedPrompt(null);
    } finally {
      setLoadingPrompts(false);
    }
  }, [selectedPrompt]);

  // 返回当前配置（用于传给 chat）
  const currentConfig: AIConfig = {
    provider: selectedProvider,
    model: selectedModel,
    sysPrompt: selectedPrompt?.content ?? '',
  };

  return {
    // 数据
    providers,
    models,
    prompts,
    currentConfig,
    
    // 状态
    selectedProvider,
    selectedModel,
    selectedPrompt,
    loadingProviders,
    loadingModels,
    loadingPrompts,
    
    // 方法
    changeProvider,
    changeModel,
    changePrompt,
    refreshModels,
    refreshPrompts,
  };
}