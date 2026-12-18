import { useState } from 'react';
import { Alert, Button, Card, Form, Input, InputNumber, Select, Space, Typography, message } from 'antd';

export function InventoryFormPage({ onCancel, onSaved }: { onCancel: () => void; onSaved: () => void }) {
  const [kind, setKind] = useState<'IN' | 'OUT' | 'TRANSFER'>('OUT');
  const [qty, setQty] = useState(10);
  const availableStock = 50;
  const negativeStock = kind !== 'IN' && qty > availableStock;

  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Phiếu Nhập / Xuất / Chuyển kho</Typography.Title>}
      extra={<Button onClick={onCancel}>Quay lại</Button>}
    >
      {negativeStock && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Không đủ tồn kho: Tồn hiện tại ${availableStock}, số lượng xuất ${qty} (Chặn xuất âm kho).`}
        />
      )}
      <Form
        layout="vertical"
        style={{ maxWidth: 520 }}
        initialValues={{ warehouse: 'KHO-TONG', item: 'HH001', date: new Date().toISOString().slice(0, 10) }}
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
        <Form.Item name="warehouse" label="Kho">
          <Select
            options={[
              { value: 'KHO-TONG', label: 'Kho Tổng TP.HCM' },
              { value: 'KHO-HN', label: 'Kho Chi nhánh Hà Nội' },
            ]}
          />
        </Form.Item>
        {kind === 'TRANSFER' && (
          <Form.Item name="targetWarehouse" label="Kho nhận">
            <Select
              options={[
                { value: 'KHO-HN', label: 'Kho Chi nhánh Hà Nội' },
                { value: 'KHO-TONG', label: 'Kho Tổng TP.HCM' },
              ]}
            />
          </Form.Item>
        )}
        <Form.Item name="item" label="Vật tư / Hàng hóa">
          <Select options={[{ value: 'HH001', label: 'HH001 — Máy in laser Canon LBP2900' }]} />
        </Form.Item>
        <Form.Item name="date" label="Ngày chứng từ">
          <Input type="date" />
        </Form.Item>
        <Form.Item label={`Số lượng (Tồn hiện tại: ${availableStock})`}>
          <InputNumber min={1} value={qty} onChange={(v) => setQty(v ?? 1)} style={{ width: '100%' }} />
        </Form.Item>
        <Space>
          <Button
            type="primary"
            disabled={negativeStock}
            onClick={() => {
              void message.success('Đã ghi sổ phiếu kho');
              onSaved();
            }}
          >
            Ghi sổ
          </Button>
          <Button onClick={onCancel}>Hủy</Button>
        </Space>
      </Form>
    </Card>
  );
}
