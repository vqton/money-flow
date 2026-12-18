import { Alert, Button, Card, Form, Input, Typography } from 'antd';
import { Controller, useForm } from 'react-hook-form';
import { z } from 'zod';
import { useState } from 'react';
import { authApi } from '../api/client';

const loginSchema = z.object({
  username: z.string().min(1, 'Vui lòng nhập tên đăng nhập'),
  password: z.string().min(1, 'Vui lòng nhập mật khẩu'),
});

type LoginValues = z.infer<typeof loginSchema>;

export function LoginPage({ onSuccess }: { onSuccess: () => void }) {
  const [error, setError] = useState<string | null>(null);
  const { control, handleSubmit, formState } = useForm<LoginValues>({
    defaultValues: { username: '', password: '' },
  });

  const onSubmit = async (values: LoginValues) => {
    setError(null);
    const parsed = loginSchema.safeParse(values);
    if (!parsed.success) {
      setError(parsed.error.issues[0]?.message ?? 'Dữ liệu không hợp lệ');
      return;
    }
    try {
      await authApi.login(parsed.data.username, parsed.data.password);
      onSuccess();
    } catch (e) {
      setError(e instanceof Error ? e.message : 'Đăng nhập thất bại');
    }
  };

  return (
    <div style={{ display: 'flex', justifyContent: 'center', alignItems: 'center', minHeight: '100vh', background: '#f8fafc' }}>
      <Card style={{ width: 380 }}>
        <Typography.Title level={4} style={{ marginTop: 0 }}>
          Đăng nhập Hệ thống Kế toán
        </Typography.Title>
        {error && <Alert type="error" message={error} style={{ marginBottom: 16 }} />}
        <Form layout="vertical" onFinish={handleSubmit(onSubmit)}>
          <Form.Item label="Tên đăng nhập">
            <Controller
              name="username"
              control={control}
              render={({ field }) => <Input {...field} autoFocus />}
            />
          </Form.Item>
          <Form.Item label="Mật khẩu">
            <Controller
              name="password"
              control={control}
              render={({ field }) => <Input.Password {...field} />}
            />
          </Form.Item>
          <Button type="primary" htmlType="submit" block loading={formState.isSubmitting}>
            Đăng nhập
          </Button>
        </Form>
      </Card>
    </div>
  );
}
