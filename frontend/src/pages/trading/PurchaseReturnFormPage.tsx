import { useState } from 'react';
import { Alert, Button, Card, Form, Input, InputNumber, Select, Space, Typography, message } from 'antd';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import {
  tradingApi,
  type PeriodDto,
  type PurchaseReturnResult,
  type ReturnableReceiptItem,
} from '../../api/client';
import { formatScaledDecimal, parseDecimalScaled, resolvePostingPeriodStatus } from '../gl/VoucherFormPage';

export interface PurchaseReturnFormPageProps {
  periods?: PeriodDto[];
  onCancel: () => void;
  onSaved: () => void;
}

export function computePurchaseReturnPreviewScaled(qtyRaw: string, unitCostRaw: string): bigint | null {
  const qty = parseDecimalScaled(qtyRaw);
  const unitCost = parseDecimalScaled(unitCostRaw);
  if (qty === null || unitCost === null || qty <= 0n || unitCost <= 0n) {
    return null;
  }
  return (qty * unitCost) / 10_000n;
}

export function PurchaseReturnFormPage({ periods = [], onCancel }: PurchaseReturnFormPageProps) {
  const queryClient = useQueryClient();
  const [selectedMovementId, setSelectedMovementId] = useState<number | undefined>(undefined);
  const [postingDate, setPostingDate] = useState(() => new Date().toISOString().slice(0, 10));
  const [qty, setQty] = useState('1');
  const [idempotencyKey, setIdempotencyKey] = useState(
    () => `pret-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`,
  );
  const [postedResult, setPostedResult] = useState<PurchaseReturnResult | null>(null);

  const receiptsQuery = useQuery({
    queryKey: ['trading', 'purchase-returns', 'eligible'],
    queryFn: tradingApi.listReturnableReceipts,
  });
  const receipts = receiptsQuery.data ?? [];
  const selectedReceipt: ReturnableReceiptItem | undefined = receipts.find(
    (r) => r.movement_id === selectedMovementId,
  );

  const periodStatus = resolvePostingPeriodStatus(postingDate, periods);
  const previewTotal = selectedReceipt
    ? computePurchaseReturnPreviewScaled(qty, selectedReceipt.unit_cost)
    : null;
  const remainingQtyScaled = selectedReceipt ? parseDecimalScaled(selectedReceipt.remaining_qty) : null;
  const returnQtyScaled = parseDecimalScaled(qty);
  const exceedsRemaining =
    remainingQtyScaled !== null && returnQtyScaled !== null && returnQtyScaled > remainingQtyScaled;
  const noRemainingQty = remainingQtyScaled !== null && remainingQtyScaled <= 0n;

  const createMutation = useMutation({
    mutationFn: (values: { description: string }) => {
      if (!selectedReceipt) {
        return Promise.reject(new Error('Vui lòng chọn chứng từ mua hàng gốc'));
      }
      if (exceedsRemaining || noRemainingQty) {
        return Promise.reject(new Error('Số lượng trả lại vượt quá số lượng còn có thể trả'));
      }
      return tradingApi.createPurchaseReturn({
        supplier_id: selectedReceipt.supplier_id,
        warehouse_id: selectedReceipt.warehouse_id,
        item_id: selectedReceipt.item_id,
        posting_date: postingDate,
        qty: qty.trim(),
        original_unit_cost: selectedReceipt.unit_cost,
        original_voucher_id: selectedReceipt.voucher_id,
        original_movement_id: selectedReceipt.movement_id,
        description: values.description,
        idempotency_key: idempotencyKey,
      });
    },
    onSuccess: async (res) => {
      setPostedResult(res);
      setIdempotencyKey(`pret-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`);
      if (remainingQtyScaled !== null && returnQtyScaled !== null) {
        const nextRem = remainingQtyScaled - returnQtyScaled;
        setQty(nextRem > 0n ? formatScaledDecimal(nextRem).replace(/\./g, '').replace(',', '.') : '0');
      }
      await queryClient.invalidateQueries({ queryKey: ['trading', 'purchase-returns', 'eligible'] });
      await queryClient.invalidateQueries({ queryKey: ['trading', 'reconciliation'] });
      await queryClient.invalidateQueries({ queryKey: ['treasury', 'ar-ap-summary'] });
      await queryClient.invalidateQueries({ queryKey: ['trading', 'purchases'] });
      void message.success(`Đã ghi sổ trả lại hàng mua: ${res.voucher.voucher_number}`);
    },
    onError: (err: Error) => void message.error(err.message),
  });

  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Trả lại Hàng mua (Giảm Kho & Công nợ 331)</Typography.Title>}
      extra={<Button onClick={onCancel}>Quay lại</Button>}
    >
      {receiptsQuery.isError && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Không tải được danh sách phiếu mua gốc: ${(receiptsQuery.error as Error).message}`}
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
      {exceedsRemaining && (
        <Alert
          type="warning"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Số lượng trả lại (${qty}) vượt quá số lượng còn có thể trả (${selectedReceipt?.remaining_qty ?? '0'}).`}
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
          message={`Đã ghi sổ chứng từ ${postedResult.voucher.voucher_number}`}
          description={`Giá trị trả lại: ${postedResult.return_value ?? '—'} đ | Tồn kho còn: ${postedResult.qty_on_hand ?? '—'}`}
        />
      )}
      <Form
        layout="vertical"
        style={{ maxWidth: 560 }}
        initialValues={{ description: 'Trả lại hàng mua theo đơn giá nhập gốc' }}
        onFinish={(values) => {
          if (!selectedReceipt || previewTotal === null || previewTotal <= 0n || exceedsRemaining || noRemainingQty) {
            void message.error('Vui lòng kiểm tra chứng từ gốc và số lượng trả lại');
            return;
          }
          createMutation.mutate(values);
        }}
      >
        <Form.Item label="Chứng từ mua hàng gốc" required>
          <Select
            showSearch
            optionFilterProp="label"
            value={selectedMovementId}
            onChange={(val) => {
              setSelectedMovementId(val);
              const found = receipts.find((r) => r.movement_id === val);
              if (found) setQty(found.remaining_qty);
            }}
            placeholder="Chọn hóa đơn mua gốc..."
            options={receipts.map((r) => ({
              value: r.movement_id,
              label: `${r.invoice_no} — ${r.supplier} | ${r.item_sku} (Nhập: ${r.original_qty}, Đã trả: ${r.returned_qty}, Còn: ${r.remaining_qty})`,
            }))}
          />
        </Form.Item>
        {selectedReceipt && (
          <Typography.Paragraph type="secondary">
            Kho: <strong>{selectedReceipt.warehouse}</strong> | Mặt hàng: <strong>{selectedReceipt.item_sku}</strong> | SL gốc:{' '}
            <strong>{selectedReceipt.original_qty}</strong> | Đã trả: <strong>{selectedReceipt.returned_qty}</strong> | Còn lại:{' '}
            <strong>{selectedReceipt.remaining_qty}</strong> | Đơn giá gốc: <strong>{selectedReceipt.unit_cost} đ</strong>
          </Typography.Paragraph>
        )}
        <Form.Item label="Ngày chứng từ trả lại" required>
          <Input type="date" value={postingDate} onChange={(e) => setPostingDate(e.target.value)} />
        </Form.Item>
        <Form.Item label="Số lượng trả lại" required>
          <InputNumber stringMode value={qty} onChange={(v) => setQty(v ?? '')} style={{ width: '100%' }} />
        </Form.Item>
        <Form.Item name="description" label="Diễn giải" rules={[{ required: true }]}>
          <Input />
        </Form.Item>
        <Typography.Paragraph strong>
          Giá trị trả lại (theo giá nhập gốc):{' '}
          {previewTotal !== null ? `${formatScaledDecimal(previewTotal)} đ` : '—'}
        </Typography.Paragraph>
        <Space>
          <Button
            type="primary"
            htmlType="submit"
            loading={createMutation.isPending}
            disabled={
              createMutation.isPending ||
              exceedsRemaining ||
              noRemainingQty ||
              (periods.length > 0 && periodStatus.state === 'CLOSED')
            }
          >
            Ghi sổ trả lại hàng mua
          </Button>
          <Button onClick={onCancel}>Hủy</Button>
        </Space>
      </Form>
    </Card>
  );
}
