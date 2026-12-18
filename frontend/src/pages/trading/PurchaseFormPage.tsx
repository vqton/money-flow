import { Button, Card, Checkbox, Form, Input, InputNumber, Select, Space, Typography, message } from 'antd';
import { useMutation, useQueryClient } from '@tanstack/react-query';
import { tradingApi } from '../../api/client';

export function PurchaseFormPage({ onCancel, onSaved }: { onCancel: () => void; onSaved: () => void }) {
  const queryClient = useQueryClient();
  const createMutation = useMutation({
    mutationFn: (values: Record<string, unknown>) => tradingApi.createPurchase(values),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ['trading', 'purchases'] });
      void message.success('Đã ghi sổ hóa đơn mua hàng');
      onSaved();
    },
    onError: (err: Error) => void message.error(err.message),
  });

  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Lập Hóa đơn Mua hàng</Typography.Title>}
      extra={<Button onClick={onCancel}>Quay lại</Button>}
    >
      <Form
        layout="vertical"
        style={{ maxWidth: 560 }}
        initialValues={{ date: new Date().toISOString().slice(0, 10), autoWarehouse: true, amount: 0, vatRate: 10 }}
        onFinish={(values) => createMutation.mutate(values)}
      >
        <Form.Item name="supplier" label="Nhà cung cấp" rules={[{ required: true }]}>
          <Input placeholder="MST / Tên nhà cung cấp..." />
        </Form.Item>
        <Form.Item name="serial" label="Ký hiệu hóa đơn" rules={[{ required: true }]}>
          <Input placeholder="VD: 1C26TAA" />
        </Form.Item>
        <Form.Item name="invoiceNo" label="Số hóa đơn" rules={[{ required: true }]}>
          <Input />
        </Form.Item>
        <Form.Item name="date" label="Ngày hóa đơn" rules={[{ required: true }]}>
          <Input type="date" />
        </Form.Item>
        <Form.Item name="amount" label="Tiền hàng chưa thuế (VND)" rules={[{ required: true }]}>
          <InputNumber min={1} style={{ width: '100%' }} />
        </Form.Item>
        <Form.Item name="vatRate" label="Thuế suất GTGT">
          <Select options={[{ value: 0, label: '0%' }, { value: 8, label: '8%' }, { value: 10, label: '10%' }]} />
        </Form.Item>
        <Form.Item name="autoWarehouse" valuePropName="checked">
          <Checkbox>Tự động lập Phiếu Nhập kho</Checkbox>
        </Form.Item>
        <Space>
          <Button type="primary" htmlType="submit" loading={createMutation.isPending}>Ghi sổ</Button>
          <Button onClick={onCancel}>Hủy</Button>
        </Space>
      </Form>
    </Card>
  );
}
