/**
 * 控制面板组件
 * 左侧控制面板区域
 */
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { useAuth } from '@/hooks/control';

export function ControlPanel() {
  const { login, logout, loading, error, isAuthenticated } = useAuth();

  const handleLogin = async () => {
    try {
      await login();
      console.log('登录成功');
    } catch (err) {
      console.error('登录失败:', err);
    }
  };

  const handleLogout = () => {
    logout();
    console.log('已登出');
  };

  return (
    <div className="w-1/3 flex flex-col gap-4">
      <Card className="bg-zinc-900 border-zinc-800 h-full">
        <CardHeader>
          <CardTitle className="text-zinc-100">系统设置 (shadcn)</CardTitle>
        </CardHeader>
        <CardContent className="flex flex-col gap-3">
          <p className="text-sm text-zinc-400">
            {isAuthenticated ? '✅ 已登录' : '❌ 未登录'}
          </p>
          
          {error && (
            <p className="text-sm text-red-500">
              错误: {error}
            </p>
          )}

          {isAuthenticated ? (
            <Button 
              variant="outline" 
              className="border-zinc-700 text-zinc-200 hover:bg-zinc-800"
              onClick={handleLogout}
              disabled={loading}
            >
              {loading ? '处理中...' : '登出'}
            </Button>
          ) : (
            <Button 
              onClick={handleLogin}
              disabled={loading}
            >
              {loading ? '登录中...' : '登录'}
            </Button>
          )}
        </CardContent>
      </Card>
    </div>
  );
}

