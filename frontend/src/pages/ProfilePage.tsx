import { Button, Card, Descriptions, Form, Input, Typography, message } from 'antd';
import type { AuthMe } from '../api/client';

export function ProfilePage({ me }: { me: AuthMe }) {
  return (
    <Card title={<Typography.Title level={4} style={{ margin: 0 }}>Hồ sơ & Đổi mật khẩu</Typography.Title>}>
      <Descriptions bordered column={2} style={{ marginBottom: 24 }}>
        <Descriptions.Item label="Tên đăng nhập">{me.username}</Descriptions.Item>
        <Descriptions.Item label="Họ và tên">{me.full_name}</Descriptions.Item>
      </Descriptions>
      <Form
        layout="vertical"
        style={{ maxWidth: 420 }}
        onFinish={() => void message.success('Đã cập nhật mật khẩu')}
      >
        <Form.Item name="oldPassword" label="Mật khẩu hiện tại" rules={[{ required: true }]}>
          <Input.Password />
        </Form.Item>
        <Form.Item name="newPassword" label="Mật khẩu mới" rules={[{ required: true, min: 8 }]}>
          <Input.Password />
        </Form.Item>
        <Form.Item
          name="confirmPassword"
          label="Xác nhận mật khẩu mới"
          dependencies={['newPassword']}
          rules={[
            { required: true },
            ({ getFieldValue }) => ({
              validator(_, value) {
                if (!value || getFieldValue('newPassword') === value) {
                  return Promise.resolve();
                }
                return Promise.reject(new Error('Mật khẩu xác nhận không khớp'));
              },
            }),
          ]}
        >
          <Input.Password />
        </Form.Item>
        <Button type="primary" htmlType="submit">Đổi mật khẩu</Button>
      </Form>
    </Card>
  );
}
