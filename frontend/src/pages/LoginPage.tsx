import { Alert, Button, Card, Divider, Form, Input, Space, Tag, Typography } from 'antd';
import { Controller, useForm } from 'react-hook-form';
import { z } from 'zod';
import { useState } from 'react';
import { ApiClientError, authApi } from '../api/client';

const loginSchema = z.object({
  username: z.string().trim().min(1, 'Vui lòng nhập tên đăng nhập'),
  password: z.string().min(1, 'Vui lòng nhập mật khẩu'),
});

type LoginValues = z.infer<typeof loginSchema>;

export function mapLoginError(err: unknown): string {
  if (err instanceof ApiClientError) {
    if (err.status === 401) {
      return 'Sai tên đăng nhập hoặc mật khẩu';
    }
    if (err.status === 429) {
      return 'Tài khoản hoặc IP tạm khóa do đăng nhập sai quá nhiều lần. Vui lòng thử lại sau.';
    }
    return err.message;
  }
  return err instanceof Error ? err.message : 'Đăng nhập thất bại';
}

export function LoginPage({ onSuccess }: { onSuccess: () => void }) {
  const [error, setError] = useState<string | null>(null);
  const [fieldErrors, setFieldErrors] = useState<Partial<Record<keyof LoginValues, string>>>({});
  const { control, handleSubmit, formState } = useForm<LoginValues>({
    defaultValues: { username: '', password: '' },
  });

  const onSubmit = async (values: LoginValues) => {
    setError(null);
    setFieldErrors({});
    const parsed = loginSchema.safeParse(values);
    if (!parsed.success) {
      const nextErrors: Partial<Record<keyof LoginValues, string>> = {};
      for (const issue of parsed.error.issues) {
        const key = issue.path[0] as keyof LoginValues | undefined;
        if (key && !nextErrors[key]) {
          nextErrors[key] = issue.message;
        }
      }
      setFieldErrors(nextErrors);
      return;
    }
    try {
      await authApi.login(parsed.data.username, parsed.data.password);
      onSuccess();
    } catch (e) {
      setError(mapLoginError(e));
    }
  };

  return (
    <div
      style={{
        minHeight: '100vh',
        display: 'flex',
        flexDirection: 'column',
        justifyContent: 'space-between',
        background: 'linear-gradient(135deg, #f8fafc 0%, #eef2ff 100%)',
      }}
    >
      <header
        style={{
          display: 'flex',
          flexWrap: 'wrap',
          justifyContent: 'space-between',
          alignItems: 'center',
          gap: 12,
          padding: '16px 24px',
        }}
      >
        <Space size={8}>
          <span
            style={{
              display: 'inline-flex',
              alignItems: 'center',
              justifyContent: 'center',
              width: 32,
              height: 32,
              borderRadius: 8,
              background: '#4f46e5',
              color: '#ffffff',
              fontWeight: 700,
              fontSize: 13,
            }}
          >
            MF
          </span>
          <Typography.Text strong style={{ fontSize: 16, color: '#0f172a' }}>
            MoneyFlow Kế toán
          </Typography.Text>
        </Space>
        <Tag color="indigo" style={{ margin: 0 }}>
          TT99/2025 · TT133/2016 · Luật 88/2015
        </Tag>
      </header>

      <main
        style={{
          display: 'flex',
          justifyContent: 'center',
          alignItems: 'center',
          padding: 16,
          flex: 1,
        }}
      >
        <Card
          style={{
            width: '100%',
            maxWidth: 420,
            borderRadius: 12,
            borderColor: '#e2e8f0',
            boxShadow: '0 10px 25px -5px rgba(15, 23, 42, 0.08)',
          }}
        >
          <Typography.Title level={3} style={{ marginTop: 0, marginBottom: 4, color: '#0f172a' }}>
            Đăng nhập hệ thống
          </Typography.Title>
          <Typography.Paragraph type="secondary" style={{ marginBottom: 20 }}>
            Nền tảng kế toán dịch vụ đa doanh nghiệp
          </Typography.Paragraph>

          {error && <Alert type="error" showIcon message={error} style={{ marginBottom: 16 }} />}

          <Form layout="vertical" onFinish={handleSubmit(onSubmit)}>
            <Form.Item
              label="Tên đăng nhập"
              required
              validateStatus={fieldErrors.username ? 'error' : undefined}
              help={fieldErrors.username}
            >
              <Controller
                name="username"
                control={control}
                render={({ field }) => (
                  <Input {...field} size="large" placeholder="Nhập tên đăng nhập" autoFocus />
                )}
              />
            </Form.Item>
            <Form.Item
              label="Mật khẩu"
              required
              validateStatus={fieldErrors.password ? 'error' : undefined}
              help={fieldErrors.password}
            >
              <Controller
                name="password"
                control={control}
                render={({ field }) => (
                  <Input.Password {...field} size="large" placeholder="Nhập mật khẩu" />
                )}
              />
            </Form.Item>
            <Button
              type="primary"
              htmlType="submit"
              size="large"
              block
              loading={formState.isSubmitting}
              style={{ background: '#4f46e5', borderColor: '#4f46e5', marginTop: 4 }}
            >
              Đăng nhập
            </Button>
          </Form>

          <Divider style={{ margin: '20px 0 12px' }} />
          <Typography.Text type="secondary" style={{ fontSize: 12, display: 'block', textAlign: 'center' }}>
            Tài khoản do Quản trị viên nội bộ cấp.
          </Typography.Text>
        </Card>
      </main>

      <footer style={{ textAlign: 'center', padding: '12px 16px' }}>
        <Typography.Text type="secondary" style={{ fontSize: 12 }}>
          MoneyFlow Accounting Engine · Double-Entry · Server-Derived Auth
        </Typography.Text>
      </footer>
    </div>
  );
}
