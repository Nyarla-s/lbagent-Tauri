/**
 * 控制面板组件
 * 左侧控制面板区域
 */
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { useAuth } from '@/hooks/control';
import { useTheme } from '@/hooks/useTheme';
import { Sun, Moon } from 'lucide-react';

export function ControlPanel() {
  const { login, logout, loading, error, isAuthenticated } = useAuth();
  const { themeMode, toggleTheme } = useTheme();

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
    <div className="w-80 flex-shrink-0 flex flex-col gap-4">
      <Card className={`${themeMode === 'light' ? 'bg-card shadow-lg' : 'bg-secondary/50'} border-border h-full flex flex-col transition-shadow`}>
        <CardHeader>
          <CardTitle className="text-card-foreground">系统设置</CardTitle>
        </CardHeader>
          <CardContent className="flex flex-col gap-3 flex-1">

              {error && (
                  <p className="text-sm text-destructive">
                      错误: {error}
                  </p>
              )}

              {/* 底部按钮区域 */}
              <div className="mt-auto pt-4 flex gap-2">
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
                  {isAuthenticated ? (
                      <Button
                          variant="outline"
                          className="flex-1 border-border text-foreground hover:bg-accent"
                          onClick={handleLogout}
                          disabled={loading}
                      >
                          {loading ? '处理中...' : '登出'}
                      </Button>
                  ) : (
                      <Button
                          className="flex-1"
                          onClick={handleLogin}
                          disabled={loading}
                      >
                          {loading ? '登录中...' : '登录'}
                      </Button>
                  )}
              </div>
          </CardContent>
      </Card>
    </div>
  );
}

