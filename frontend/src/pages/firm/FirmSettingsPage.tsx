import { Button, Card, Form, Input, Select, Typography, message } from 'antd';

export function FirmSettingsPage() {
  return (
    <Card title={<Typography.Title level={4} style={{ margin: 0 }}>Cài đặt Văn phòng</Typography.Title>}>
      <Form
        layout="vertical"
        style={{ maxWidth: 520 }}
        initialValues={{
          firmName: 'Văn phòng Dịch vụ Kế toán Minh Tâm',
          backupDir: 'D:\\backups\\accounting',
          defaultRegime: 'TT99_2025',
        }}
        onFinish={() => void message.success('Đã lưu cài đặt văn phòng')}
      >
        <Form.Item name="firmName" label="Tên đơn vị dịch vụ kế toán" rules={[{ required: true }]}>
          <Input />
        </Form.Item>
        <Form.Item name="backupDir" label="Thư mục lưu trữ sao lưu">
          <Input />
        </Form.Item>
        <Form.Item name="defaultRegime" label="Chế độ kế toán mặc định">
          <Select
            options={[
              { value: 'TT99_2025', label: 'Thông tư 99/2025/TT-BTC' },
              { value: 'TT133_2016', label: 'Thông tư 133/2016/TT-BTC' },
            ]}
          />
        </Form.Item>
        <Button type="primary" htmlType="submit">Lưu cài đặt</Button>
      </Form>
    </Card>
  );
}
