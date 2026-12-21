import { useState } from 'react';
import { Alert, Button, Card, Form, Input, InputNumber, Select, Space, Typography, message } from 'antd';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { mdmApi, tradingApi, type PeriodDto, type TradingPurchaseResult } from '../../api/client';
import { formatScaledDecimal, parseDecimalScaled, resolvePostingPeriodStatus } from '../gl/VoucherFormPage';

export interface PurchaseFormPageProps {
  periods?: PeriodDto[];
  onCancel: () => void;
  onSaved: () => void;
}

export function computePurchasePreviewScaled(
  qtyRaw: string,
  unitCostRaw: string,
  freightRaw: string,
  vatRateRaw: string,
): bigint | null {
  const qty = parseDecimalScaled(qtyRaw);
  const unitCost = parseDecimalScaled(unitCostRaw);
  const freight = parseDecimalScaled(freightRaw || '0');
  const vatRate = parseDecimalScaled(vatRateRaw || '0');
  if (qty === null || unitCost === null || freight === null || vatRate === null || qty <= 0n) {
    return null;
  }
  const goods = (qty * unitCost) / 10_000n;
  const invTotal = goods + freight;
  const vat = (invTotal * vatRate) / 1_000_000n;
  return invTotal + vat;
}

export function PurchaseFormPage({ periods = [], onCancel }: PurchaseFormPageProps) {
  const queryClient = useQueryClient();
  const [postingDate, setPostingDate] = useState(() => new Date().toISOString().slice(0, 10));
  const [qty, setQty] = useState('1');
  const [unitCost, setUnitCost] = useState('0');
  const [freightCost, setFreightCost] = useState('0');
  const [vatRate, setVatRate] = useState('10');
  const [idempotencyKey, setIdempotencyKey] = useState(
    () => `pur-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`,
  );
  const [postedResult, setPostedResult] = useState<TradingPurchaseResult | null>(null);

  const suppliersQuery = useQuery({ queryKey: ['mdm', 'suppliers'], queryFn: mdmApi.listSuppliers });
  const warehousesQuery = useQuery({ queryKey: ['mdm', 'warehouses'], queryFn: mdmApi.listWarehouses });
  const itemsQuery = useQuery({ queryKey: ['mdm', 'items'], queryFn: mdmApi.listItems });
  const suppliers = suppliersQuery.data ?? [];
  const warehouses = warehousesQuery.data ?? [];
  const items = itemsQuery.data ?? [];
  const masterDataError = suppliersQuery.error ?? warehousesQuery.error ?? itemsQuery.error;

  const periodStatus = resolvePostingPeriodStatus(postingDate, periods);
  const previewTotal = computePurchasePreviewScaled(qty, unitCost, freightCost, vatRate);

  const createMutation = useMutation({
    mutationFn: (values: {
      supplier_id: number;
      warehouse_id: number;
      item_id: number;
      description: string;
    }) =>
      tradingApi.createPurchase({
        supplier_id: values.supplier_id,
        warehouse_id: values.warehouse_id,
        item_id: values.item_id,
        posting_date: postingDate,
        qty: qty.trim(),
        unit_cost: unitCost.trim(),
        freight_cost: freightCost.trim() || '0',
        vat_rate: vatRate,
        description: values.description,
        idempotency_key: idempotencyKey,
      }),
    onSuccess: async (res) => {
      setPostedResult(res);
      setIdempotencyKey(`pur-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`);
      await queryClient.invalidateQueries({ queryKey: ['trading', 'reconciliation'] });
      await queryClient.invalidateQueries({ queryKey: ['treasury', 'ar-ap-summary'] });
      void message.success(`Đã ghi sổ mua hàng: ${res.voucher.voucher_number}`);
    },
    onError: (err: Error) => void message.error(err.message),
  });

  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Lập Hóa đơn Mua hàng (Nhập kho & Công nợ 331)</Typography.Title>}
      extra={<Button onClick={onCancel}>Quay lại</Button>}
    >
      {masterDataError && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Không tải được danh mục: ${(masterDataError as Error).message}`}
        />
      )}
      {periods.length > 0 && periodStatus.state === 'CLOSED' && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Kỳ kế toán ${periodStatus.periodCode} đã khóa — máy chủ sẽ từ chối ghi sổ.`}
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
      {postedResult && (
        <Alert
          type="success"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Đã ghi sổ chứng từ ${postedResult.voucher.voucher_number} (Kỳ ${postedResult.voucher.period_code})`}
          description={`Tổng phải trả 331: ${postedResult.total_payable ?? '—'} đ | Tồn kho mới: ${postedResult.qty_on_hand ?? '—'}`}
        />
      )}
      <Form
        layout="vertical"
        style={{ maxWidth: 560 }}
        initialValues={{ description: 'Mua hàng nhập kho', idempotency_key: idempotencyKey }}
        onFinish={(values) => {
          if (previewTotal === null || previewTotal <= 0n) {
            void message.error('Số lượng và đơn giá phải hợp lệ (> 0)');
            return;
          }
          createMutation.mutate(values);
        }}
      >
        <Form.Item name="supplier_id" label="Nhà cung cấp" rules={[{ required: true, message: 'Chọn nhà cung cấp' }]}>
          <Select
            showSearch
            optionFilterProp="label"
            placeholder="Chọn nhà cung cấp..."
            options={suppliers.map((s) => ({ value: s.id, label: `${s.code} — ${s.name}` }))}
          />
        </Form.Item>
        <Form.Item name="warehouse_id" label="Kho nhập" rules={[{ required: true, message: 'Chọn kho' }]}>
          <Select
            placeholder="Chọn kho..."
            options={warehouses.map((w) => ({ value: w.id, label: `${w.code} — ${w.name}` }))}
          />
        </Form.Item>
        <Form.Item name="item_id" label="Hàng hóa" rules={[{ required: true, message: 'Chọn hàng hóa' }]}>
          <Select
            showSearch
            optionFilterProp="label"
            placeholder="Chọn mặt hàng..."
            options={items.map((i) => ({ value: i.id, label: `${i.sku} — ${i.name} (${i.uom})` }))}
          />
        </Form.Item>
        <Form.Item label="Ngày chứng từ" required>
          <Input type="date" value={postingDate} onChange={(e) => setPostingDate(e.target.value)} />
        </Form.Item>
        <Space style={{ width: '100%' }} size="middle" wrap>
          <Form.Item label="Số lượng" required>
            <InputNumber stringMode value={qty} onChange={(v) => setQty(v ?? '')} style={{ width: 140 }} />
          </Form.Item>
          <Form.Item label="Đơn giá (VND)" required>
            <InputNumber stringMode value={unitCost} onChange={(v) => setUnitCost(v ?? '')} style={{ width: 180 }} />
          </Form.Item>
          <Form.Item label="Chi phí vận chuyển (VAS 02)">
            <InputNumber stringMode value={freightCost} onChange={(v) => setFreightCost(v ?? '0')} style={{ width: 180 }} />
          </Form.Item>
        </Space>
        <Form.Item label="Thuế suất GTGT (%)">
          <Select
            value={vatRate}
            onChange={setVatRate}
            options={[{ value: '0', label: '0%' }, { value: '8', label: '8%' }, { value: '10', label: '10%' }]}
          />
        </Form.Item>
        <Form.Item name="description" label="Diễn giải" rules={[{ required: true }]}>
          <Input />
        </Form.Item>
        <Form.Item name="idempotency_key" label="Mã chống trùng (Idempotency Key)" rules={[{ required: true }]}>
          <Input readOnly />
        </Form.Item>
        <Typography.Paragraph strong>
          Ước tính tổng thanh toán: {previewTotal !== null ? `${formatScaledDecimal(previewTotal)} đ` : 'Không hợp lệ'}
        </Typography.Paragraph>
        <Space>
          <Button
            type="primary"
            htmlType="submit"
            loading={createMutation.isPending}
            disabled={createMutation.isPending || (periods.length > 0 && periodStatus.state === 'CLOSED')}
          >
            Ghi sổ mua hàng
          </Button>
          <Button onClick={onCancel}>Hủy</Button>
        </Space>
      </Form>
    </Card>
  );
}
