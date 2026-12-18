import { useState } from 'react';
import { Alert, Button, Card, Form, Input, InputNumber, Select, Space, Typography, message } from 'antd';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { inventoryApi, mdmApi } from '../../api/client';

export function InventoryFormPage({ onCancel, onSaved }: { onCancel: () => void; onSaved: () => void }) {
  const queryClient = useQueryClient();
  const [kind, setKind] = useState<'IN' | 'OUT' | 'TRANSFER'>('OUT');
  const [qty, setQty] = useState(1);

  const { data: warehouses = [] } = useQuery({
    queryKey: ['mdm', 'warehouses'],
    queryFn: mdmApi.listWarehouses,
    retry: false,
  });
  const { data: items = [] } = useQuery({
    queryKey: ['mdm', 'items'],
    queryFn: mdmApi.listItems,
    retry: false,
  });

  const createMutation = useMutation({
    mutationFn: (values: Record<string, unknown>) =>
      inventoryApi.createMovement({ ...values, kind, qty }),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ['inventory', 'movements'] });
      void message.success('Đã ghi sổ phiếu kho');
      onSaved();
    },
    onError: (err: Error) => void message.error(err.message),
  });

  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Phiếu Nhập / Xuất / Chuyển kho</Typography.Title>}
      extra={<Button onClick={onCancel}>Quay lại</Button>}
    >
      {createMutation.isError && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 16 }}
          message={(createMutation.error as Error).message}
        />
      )}
      <Form
        layout="vertical"
        style={{ maxWidth: 520 }}
        onFinish={(values) => createMutation.mutate(values)}
      >
        <Form.Item label="Loại phiếu">
          <Select
            value={kind}
            onChange={(v) => setKind(v)}
            options={[
              { value: 'IN', label: 'Phiếu Nhập kho' },
              { value: 'OUT', label: 'Phiếu Xuất kho' },
              { value: 'TRANSFER', label: 'Phiếu Chuyển kho' },
            ]}
          />
        </Form.Item>
        <Form.Item name="warehouse" label="Kho" rules={[{ required: true }]}>
          <Select
            placeholder="Chọn kho..."
            options={warehouses.map((w) => ({ value: w.code, label: `${w.code} — ${w.name}` }))}
          />
        </Form.Item>
        {kind === 'TRANSFER' && (
          <Form.Item name="targetWarehouse" label="Kho nhận" rules={[{ required: true }]}>
            <Select
              placeholder="Chọn kho nhận..."
              options={warehouses.map((w) => ({ value: w.code, label: `${w.code} — ${w.name}` }))}
            />
          </Form.Item>
        )}
        <Form.Item name="item" label="Vật tư / Hàng hóa" rules={[{ required: true }]}>
          <Select
            placeholder="Chọn vật tư / hàng hóa..."
            options={items.map((i) => ({ value: i.code, label: `${i.code} — ${i.name}` }))}
          />
        </Form.Item>
        <Form.Item name="date" label="Ngày chứng từ" rules={[{ required: true }]}>
          <Input type="date" />
        </Form.Item>
        <Form.Item label="Số lượng" required>
          <InputNumber min={1} value={qty} onChange={(v) => setQty(v ?? 1)} style={{ width: '100%' }} />
        </Form.Item>
        <Space>
          <Button type="primary" htmlType="submit" loading={createMutation.isPending}>
            Ghi sổ
          </Button>
          <Button onClick={onCancel}>Hủy</Button>
        </Space>
      </Form>
    </Card>
  );
}
