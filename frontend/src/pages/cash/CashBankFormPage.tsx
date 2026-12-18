import { Button, Card, Form, Input, InputNumber, Select, Space, Typography, message } from 'antd';
import { useMutation, useQueryClient } from '@tanstack/react-query';
import { cashApi } from '../../api/client';

export interface CashBankFormPageProps {
  onCancel: () => void;
  onSaved: () => void;
}

export function CashBankFormPage({ onCancel, onSaved }: CashBankFormPageProps) {
  const [form] = Form.useForm();
  const queryClient = useQueryClient();
  const createMutation = useMutation({
    mutationFn: (values: Record<string, unknown>) => cashApi.create(values),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ['cash', 'list'] });
      void message.success('Đã ghi sổ phiếu thu/chi');
      onSaved();
    },
    onError: (err: Error) => void message.error(err.message),
  });

  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Phiếu Thu / Chi / Báo Có / Báo Nợ</Typography.Title>}
      extra={<Button onClick={onCancel}>Quay lại</Button>}
    >
      <Form
        form={form}
        layout="vertical"
        style={{ maxWidth: 560 }}
        initialValues={{
          kind: 'RECEIPT_CASH',
          account: '1111',
          date: new Date().toISOString().slice(0, 10),
          amount: 1,
        }}
        onFinish={(values) => createMutation.mutate(values)}
      >
        <Form.Item name="kind" label="Loại chứng từ" rules={[{ required: true }]}>
          <Select
            options={[
              { value: 'RECEIPT_CASH', label: 'Phiếu thu tiền mặt (111)' },
              { value: 'PAYMENT_CASH', label: 'Phiếu chi tiền mặt (111)' },
              { value: 'CREDIT_BANK', label: 'Báo Có ngân hàng (112)' },
              { value: 'DEBIT_BANK', label: 'Báo Nợ ngân hàng (112)' },
            ]}
          />
        </Form.Item>
        <Form.Item name="account" label="Quỹ / Tài khoản Ngân hàng" rules={[{ required: true }]}>
          <Select
            options={[
              { value: '1111', label: '1111 — Quỹ tiền mặt VND' },
              { value: '1121', label: '1121 — Vietcombank VND' },
            ]}
          />
        </Form.Item>
        <Form.Item name="date" label="Ngày chứng từ" rules={[{ required: true }]}>
          <Input type="date" />
        </Form.Item>
        <Form.Item name="partner" label="Đối tượng" rules={[{ required: true }]}>
          <Input placeholder="Tên khách hàng / nhà cung cấp..." />
        </Form.Item>
        <Form.Item name="amount" label="Số tiền (VND)" rules={[{ required: true }]}>
          <InputNumber min={1} style={{ width: '100%' }} />
        </Form.Item>
        <Form.Item name="description" label="Diễn giải">
          <Input />
        </Form.Item>
        <Space>
          <Button type="primary" htmlType="submit" loading={createMutation.isPending}>Ghi sổ</Button>
          <Button onClick={onCancel}>Hủy</Button>
        </Space>
      </Form>
    </Card>
  );
}
