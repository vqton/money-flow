import { Spin } from 'antd';
import { BrowserRouter } from 'react-router-dom';
import { useQuery, useQueryClient } from '@tanstack/react-query';
import { authApi } from './api/client';
import { LoginPage } from './pages/LoginPage';
import { WorkspacePage } from './pages/WorkspacePage';

export function App() {
  const queryClient = useQueryClient();
  const { data: me, isLoading, isError, refetch } = useQuery({
    queryKey: ['auth', 'me'],
    queryFn: authApi.me,
    retry: false,
  });

  if (isLoading) {
    return (
      <div style={{ display: 'flex', justifyContent: 'center', alignItems: 'center', minHeight: '100vh' }}>
        <Spin size="large" />
      </div>
    );
  }

  if (isError || !me) {
    return <LoginPage onSuccess={() => void refetch()} />;
  }

  return (
    <BrowserRouter>
      <WorkspacePage
        me={me}
        onLogout={() => {
          queryClient.clear();
          if (typeof window !== 'undefined') {
            window.history.replaceState(null, '', '/');
          }
          void refetch();
        }}
      />
    </BrowserRouter>
  );
}
