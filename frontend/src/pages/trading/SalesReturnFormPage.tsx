import { useState } from 'react';
import { Alert, Button, Card, Form, Input, InputNumber, Select, Space, Typography, message } from 'antd';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { mdmApi, tradingApi, type PeriodDto, type SalesReturnResult } from '../../api/client';
import { formatScaledDecimal, parseDecimalScaled, resolvePostingPeriodStatus } from '../gl/VoucherFormPage';

export interface SalesReturnFormPageProps {
  periods?: PeriodDto[];
  onCancel: () => void;
  onSaved: () => void;
}

export function computeSalesReturnPreviewScaled(
  qtyRaw: string,
  unitPriceRaw: string,
  vatRateRaw: string,
): bigint | null {
  const qty = parseDecimalScaled(qtyRaw);
  const unitPrice = parseDecimalScaled(unitPriceRaw);
  const vatRate = parseDecimalScaled(vatRateRaw || '0');
  if (qty === null || unitPrice === null || vatRate === null || qty <= 0n || unitPrice <= 0n) {
    return null;
  }
  const net = (qty * unitPrice) / 10_000n;
  const vat = (net * vatRate) / 1_000_000n;
  return net + vat;
}

export function SalesReturnFormPage({ periods = [], onCancel }: SalesReturnFormPageProps) {
  const queryClient = useQueryClient();
  const [selectedMovementId, setSelectedMovementId] = useState<number | undefined>(undefined);
  const [customerId, setCustomerId] = useState<number | undefined>(undefined);
  const [postingDate, setPostingDate] = useState(() => new Date().toISOString().slice(0, 10));
  const [qty, setQty] = useState('1');
  const [unitPrice, setUnitPrice] = useState('0');
  const [vatRate, setVatRate] = useState('10');
  const [idempotencyKey, setIdempotencyKey] = useState(
    () => `sret-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`,
  );
  const [postedResult, setPostedResult] = useState<SalesReturnResult | null>(null);

  const movementsQuery = useQuery({ queryKey: ['inventory', 'movements'], queryFn: tradingApi.listMovements });
  const customersQuery = useQuery({ queryKey: ['mdm', 'customers'], queryFn: mdmApi.listCustomers });
  const issueMovements = (movementsQuery.data ?? []).filter(
    (m) => m.movement_type === 'ISSUE' && m.status === 'POSTED',
  );
  const selectedIssue = issueMovements.find((m) => m.id === selectedMovementId);
  const customers = customersQuery.data ?? [];
  const masterError = movementsQuery.error ?? customersQuery.error;

  const periodStatus = resolvePostingPeriodStatus(postingDate, periods);
  const previewTotal = computeSalesReturnPreviewScaled(qty, unitPrice, vatRate);

  const createMutation = useMutation({
    mutationFn: (values: { description: string }) => {
      if (!selectedIssue || !customerId) {
        return Promise.reject(new Error('Vui lòng chọn phiếu xuất bán gốc và khách hàng'));
      }
      return tradingApi.postSalesReturn({
        customer_id: customerId,
        warehouse_id: selectedIssue.warehouse_id,
        item_id: selectedIssue.item_id,
        original_movement_id: selectedIssue.id,
        posting_date: postingDate,
        qty: qty.trim(),
        unit_price: unitPrice.trim(),
        vat_rate: vatRate,
        description: values.description,
        idempotency_key: idempotencyKey,
      });
    },
    onSuccess: async (res) => {
      setPostedResult(res);
      setIdempotencyKey(`sret-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`);
      await queryClient.invalidateQueries({ queryKey: ['inventory', 'movements'] });
      await queryClient.invalidateQueries({ queryKey: ['treasury', 'ar-ap-summary'] });
      await queryClient.invalidateQueries({ queryKey: ['trading', 'reconciliation'] });
      void message.success(`Đã ghi sổ hàng bán bị trả lại: ${res.voucher.voucher_number}`);
    },
    onError: (err: Error) => void message.error(err.message),
  });

  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Hàng bán bị trả lại (TK 521 / 3331 / 131 & Nhập lại kho 156)</Typography.Title>}
      extra={<Button onClick={onCancel}>Quay lại</Button>}
    >
      {masterError && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Không tải được danh sách phiếu xuất: ${(masterError as Error).message}`}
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
        <Alert type="error" showIcon style={{ marginBottom: 16 }} message={(createMutation.error as Error).message} />
      )}
      {postedResult && (
        <Alert
          type="success"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Đã ghi sổ chứng từ ${postedResult.voucher.voucher_number}`}
          description={`Giá vốn hoàn nhập (632): ${postedResult.cogs_reversed ?? '—'} đ | Tồn kho mới: ${postedResult.qty_on_hand ?? '—'}`}
        />
      )}
      <Form
        layout="vertical"
        style={{ maxWidth: 620 }}
        initialValues={{ description: 'Hàng bán bị trả lại', idempotency_key: idempotencyKey }}
        onFinish={(values) => {
          if (previewTotal === null || previewTotal <= 0n) {
            void message.error('Số lượng và đơn giá bán phải hợp lệ (> 0)');
            return;
          }
          createMutation.mutate(values);
        }}
      >
        <Form.Item label="Phiếu xuất bán gốc" required>
          <Select
            showSearch
            optionFilterProp="label"
            placeholder="Chọn phiếu xuất bán hàng (ISSUE)..."
            value={selectedMovementId}
            onChange={setSelectedMovementId}
            options={issueMovements.map((m) => ({
              value: m.id,
              label: `${m.voucher_number ?? `#${m.id}`} | ${m.item_sku} (${m.qty} @ ${m.warehouse_name}) — ${m.movement_date}`,
            }))}
          />
        </Form.Item>
        <Form.Item label="Khách hàng" required>
          <Select
            showSearch
            optionFilterProp="label"
            placeholder="Chọn khách hàng..."
            value={customerId}
            onChange={setCustomerId}
            options={customers.map((c) => ({ value: c.id, label: `${c.code} — ${c.name}` }))}
          />
        </Form.Item>
        <Form.Item label="Ngày chứng từ" required>
          <Input type="date" value={postingDate} onChange={(e) => setPostingDate(e.target.value)} />
        </Form.Item>
        <Space style={{ width: '100%' }} size="middle" wrap>
          <Form.Item label="SL trả lại" required>
            <InputNumber stringMode value={qty} onChange={(v) => setQty(v ?? '')} style={{ width: 140 }} />
          </Form.Item>
          <Form.Item label="Đơn giá bán (VND)" required>
            <InputNumber stringMode value={unitPrice} onChange={(v) => setUnitPrice(v ?? '')} style={{ width: 180 }} />
          </Form.Item>
          <Form.Item label="Thuế suất GTGT (%)">
            <Select
              value={vatRate}
              onChange={setVatRate}
              style={{ width: 120 }}
              options={[{ value: '0', label: '0%' }, { value: '8', label: '8%' }, { value: '10', label: '10%' }]}
            />
          </Form.Item>
        </Space>
        <Form.Item name="description" label="Diễn giải" rules={[{ required: true }]}>
          <Input />
        </Form.Item>
        <Form.Item name="idempotency_key" label="Mã chống trùng (Idempotency Key)" rules={[{ required: true }]}>
          <Input readOnly />
        </Form.Item>
        <Typography.Paragraph strong>
          Giảm trừ công nợ 131 ước tính: {previewTotal !== null ? `${formatScaledDecimal(previewTotal)} đ` : 'Không hợp lệ'}
        </Typography.Paragraph>
        <Space>
          <Button
            type="primary"
            htmlType="submit"
            loading={createMutation.isPending}
            disabled={createMutation.isPending || (periods.length > 0 && periodStatus.state === 'CLOSED')}
          >
            Ghi sổ trả hàng bán (521)
          </Button>
          <Button onClick={onCancel}>Hủy</Button>
        </Space>
      </Form>
    </Card>
  );
}
