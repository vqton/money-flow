import { useState } from 'react';
import { Alert, Button, Card, Form, Input, InputNumber, Select, Space, Typography, message } from 'antd';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { mdmApi, tradingApi, type PeriodDto, type WarehouseTransferResult } from '../../api/client';
import { parseDecimalScaled, resolvePostingPeriodStatus } from '../gl/VoucherFormPage';

export interface InventoryFormPageProps {
  periods?: PeriodDto[];
  onCancel: () => void;
  onSaved: () => void;
}

export function InventoryFormPage({ periods = [], onCancel }: InventoryFormPageProps) {
  const queryClient = useQueryClient();
  const [fromWarehouseId, setFromWarehouseId] = useState<number | undefined>(undefined);
  const [toWarehouseId, setToWarehouseId] = useState<number | undefined>(undefined);
  const [itemId, setItemId] = useState<number | undefined>(undefined);
  const [movementDate, setMovementDate] = useState(() => new Date().toISOString().slice(0, 10));
  const [qty, setQty] = useState('1');
  const [idempotencyKey, setIdempotencyKey] = useState(
    () => `xfer-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`,
  );
  const [transferResult, setTransferResult] = useState<WarehouseTransferResult | null>(null);

  const warehousesQuery = useQuery({ queryKey: ['mdm', 'warehouses'], queryFn: mdmApi.listWarehouses });
  const itemsQuery = useQuery({ queryKey: ['mdm', 'items'], queryFn: mdmApi.listItems });
  const warehouses = warehousesQuery.data ?? [];
  const items = itemsQuery.data ?? [];
  const masterDataError = warehousesQuery.error ?? itemsQuery.error;

  const periodStatus = resolvePostingPeriodStatus(movementDate, periods);
  const sameWarehouse =
    fromWarehouseId !== undefined && toWarehouseId !== undefined && fromWarehouseId === toWarehouseId;
  const parsedQty = parseDecimalScaled(qty);
  const validQty = parsedQty !== null && parsedQty > 0n;

  const createMutation = useMutation({
    mutationFn: () => {
      if (!fromWarehouseId || !toWarehouseId || !itemId) {
        return Promise.reject(new Error('Vui lòng chọn kho xuất, kho nhận và hàng hóa'));
      }
      if (sameWarehouse) {
        return Promise.reject(new Error('Kho xuất và kho nhận không được trùng nhau'));
      }
      if (!validQty) {
        return Promise.reject(new Error('Số lượng chuyển kho phải > 0'));
      }
      return tradingApi.createTransfer({
        from_warehouse_id: fromWarehouseId,
        to_warehouse_id: toWarehouseId,
        item_id: itemId,
        movement_date: movementDate,
        qty: qty.trim(),
        idempotency_key: idempotencyKey,
      });
    },
    onSuccess: async (res) => {
      setTransferResult(res);
      setIdempotencyKey(`xfer-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`);
      await queryClient.invalidateQueries({ queryKey: ['trading', 'reconciliation'] });
      void message.success('Đã chuyển kho thành công (không phát sinh bút toán Sổ cái)');
    },
    onError: (err: Error) => void message.error(err.message),
  });

  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Phiếu Chuyển kho Nội bộ (D-01.8)</Typography.Title>}
      extra={<Button onClick={onCancel}>Quay lại</Button>}
    >
      <Alert
        type="info"
        showIcon
        style={{ marginBottom: 16 }}
        message="Chuyển kho nội bộ chỉ điều chuyển số lượng & giá trị giữa các kho, không tạo bút toán Sổ cái (Zero GL impact)."
      />
      {masterDataError && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Không tải được danh mục kho/hàng hóa: ${(masterDataError as Error).message}`}
        />
      )}
      {periods.length > 0 && periodStatus.state === 'CLOSED' && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Kỳ kế toán ${periodStatus.periodCode} đã khóa — máy chủ sẽ từ chối chuyển kho.`}
        />
      )}
      {sameWarehouse && (
        <Alert
          type="warning"
          showIcon
          style={{ marginBottom: 16 }}
          message="Kho xuất và kho nhận không được giống nhau."
        />
      )}
      {createMutation.isError && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 16 }}
          message={(createMutation.error as Error).message}
        />
      )}
      {transferResult && (
        <Alert
          type="success"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Đã chuyển ${transferResult.qty} đơn vị (Giá trị điều chuyển: ${transferResult.transfer_value} đ)`}
          description="Sổ cái (GL): Không thay đổi (gl_impact = false)."
        />
      )}
      <Form layout="vertical" style={{ maxWidth: 520 }} onFinish={() => createMutation.mutate()}>
        <Form.Item label="Kho xuất" required>
          <Select
            value={fromWarehouseId}
            onChange={setFromWarehouseId}
            placeholder="Chọn kho xuất..."
            options={warehouses.map((w) => ({ value: w.id, label: `${w.code} — ${w.name}` }))}
          />
        </Form.Item>
        <Form.Item label="Kho nhận" required>
          <Select
            value={toWarehouseId}
            onChange={setToWarehouseId}
            placeholder="Chọn kho nhận..."
            options={warehouses.map((w) => ({ value: w.id, label: `${w.code} — ${w.name}` }))}
          />
        </Form.Item>
        <Form.Item label="Vật tư / Hàng hóa" required>
          <Select
            showSearch
            optionFilterProp="label"
            value={itemId}
            onChange={setItemId}
            placeholder="Chọn vật tư / hàng hóa..."
            options={items.map((i) => ({ value: i.id, label: `${i.sku} — ${i.name} (${i.uom})` }))}
          />
        </Form.Item>
        <Form.Item label="Ngày chuyển kho" required>
          <Input type="date" value={movementDate} onChange={(e) => setMovementDate(e.target.value)} />
        </Form.Item>
        <Form.Item label="Số lượng chuyển" required>
          <InputNumber stringMode value={qty} onChange={(v) => setQty(v ?? '')} style={{ width: '100%' }} />
        </Form.Item>
        <Space>
          <Button
            type="primary"
            htmlType="submit"
            loading={createMutation.isPending}
            disabled={
              createMutation.isPending ||
              sameWarehouse ||
              !validQty ||
              (periods.length > 0 && periodStatus.state === 'CLOSED')
            }
          >
            Thực hiện chuyển kho
          </Button>
          <Button onClick={onCancel}>Hủy</Button>
        </Space>
      </Form>
    </Card>
  );
}
