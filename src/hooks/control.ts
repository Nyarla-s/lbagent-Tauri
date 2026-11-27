/**
 * 认证逻辑 Hook
 * 封装登录相关的状态管理和业务逻辑
 */
import { useState, useCallback } from 'react';
import { auth } from '@/api/control';

export function useAuth() {
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [isAuthenticated, setIsAuthenticated] = useState(false);

  /** 执行登录操作 */
  const login = useCallback(async () => {
    setLoading(true);
    setError(null);
    
    try {
      const result = await auth();
      setIsAuthenticated(true);
      return result;
    } catch (err) {
      const errorMessage = err instanceof Error ? err.message : String(err);
      setError(errorMessage);
      setIsAuthenticated(false);
      throw err;
    } finally {
      setLoading(false);
    }
  }, []);

  /** 重置错误状态 */
  const clearError = useCallback(() => {
    setError(null);
  }, []);

  /** 登出操作 */
  const logout = useCallback(() => {
    setIsAuthenticated(false);
    setError(null);
  }, []);

  return {
    login,
    logout,
    clearError,
    loading,
    error,
    isAuthenticated,
  };
}

