import { useRef, useState } from 'react';
import { Alert, Button, Card, Form, Input, InputNumber, Select, Space, Typography, message } from 'antd';
import { DeleteOutlined, PlusOutlined, UploadOutlined } from '@ant-design/icons';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import {
  mdmApi,
  tradingApi,
  type ParsedEInvoiceDto,
  type PeriodDto,
  type PurchaseInvoiceResult,
} from '../../api/client';
import { formatScaledDecimal, parseDecimalScaled, resolvePostingPeriodStatus } from '../gl/VoucherFormPage';

export interface PurchaseFormPageProps {
  periods?: PeriodDto[];
  onCancel: () => void;
  onSaved: () => void;
}

export interface PurchaseLineDraft {
  key: number;
  item_id?: number;
  qty: string;
  unit_cost: string;
}

export function computePurchasePreviewScaled(
  qtyRaw: string,
  unitCostRaw: string,
  freightRaw: string,
  vatRateRaw: string,
): bigint | null {
  return computePurchaseLinesPreviewScaled([{ qty: qtyRaw, unit_cost: unitCostRaw }], freightRaw, vatRateRaw);
}

export function computePurchaseLinesPreviewScaled(
  lines: Array<{ qty: string; unit_cost: string }>,
  freightRaw: string,
  vatRateRaw: string,
): bigint | null {
  if (lines.length === 0) return null;
  const freight = parseDecimalScaled(freightRaw || '0');
  const vatRate = parseDecimalScaled(vatRateRaw || '0');
  if (freight === null || vatRate === null || freight < 0n || vatRate < 0n) return null;
  let goodsTotal = 0n;
  for (const line of lines) {
    const qty = parseDecimalScaled(line.qty);
    const unitCost = parseDecimalScaled(line.unit_cost);
    if (qty === null || unitCost === null || qty <= 0n || unitCost < 0n) return null;
    goodsTotal += (qty * unitCost) / 10_000n;
  }
  const invTotal = goodsTotal + freight;
  const vat = (invTotal * vatRate) / 1_000_000n;
  return invTotal + vat;
}

export function PurchaseFormPage({ periods = [], onCancel }: PurchaseFormPageProps) {
  const queryClient = useQueryClient();
  const [form] = Form.useForm();
  const fileInputRef = useRef<HTMLInputElement | null>(null);
  const [parsedInvoice, setParsedInvoice] = useState<ParsedEInvoiceDto | null>(null);
  const [postingDate, setPostingDate] = useState(() => new Date().toISOString().slice(0, 10));
  const [lines, setLines] = useState<PurchaseLineDraft[]>([{ key: 1, qty: '1', unit_cost: '0' }]);
  const [nextLineKey, setNextLineKey] = useState(2);
  const [freightCost, setFreightCost] = useState('0');
  const [vatRate, setVatRate] = useState('10');
  const [idempotencyKey, setIdempotencyKey] = useState(
    () => `pinv-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`,
  );
  const [postedResult, setPostedResult] = useState<PurchaseInvoiceResult | null>(null);

  const suppliersQuery = useQuery({ queryKey: ['mdm', 'suppliers'], queryFn: mdmApi.listSuppliers });
  const warehousesQuery = useQuery({ queryKey: ['mdm', 'warehouses'], queryFn: mdmApi.listWarehouses });
  const itemsQuery = useQuery({ queryKey: ['mdm', 'items'], queryFn: mdmApi.listItems });
  const suppliers = suppliersQuery.data ?? [];
  const warehouses = warehousesQuery.data ?? [];
  const items = itemsQuery.data ?? [];
  const masterDataError = suppliersQuery.error ?? warehousesQuery.error ?? itemsQuery.error;

  const periodStatus = resolvePostingPeriodStatus(postingDate, periods);
  const previewTotal = computePurchaseLinesPreviewScaled(lines, freightCost, vatRate);

  const parseXmlMutation = useMutation({
    mutationFn: (xmlContent: string) => tradingApi.parseEInvoiceXml('INPUT', xmlContent),
    onSuccess: (parsed) => {
      setParsedInvoice(parsed);
      setPostingDate(parsed.invoice_date);
      const firstRate = parsed.lines[0]?.vat_rate;
      if (firstRate === '0.10') setVatRate('10');
      else if (firstRate === '0.08') setVatRate('8');
      else if (firstRate === '0.05') setVatRate('5');
      else if (firstRate === '0' || firstRate === 'KCT') setVatRate('0');
      if (parsed.lines.length > 0) {
        setLines(
          parsed.lines.map((l, idx) => ({
            key: idx + 1,
            qty: l.qty || '1',
            unit_cost: l.unit_price || '0',
          })),
        );
        setNextLineKey(parsed.lines.length + 1);
      }
      form.setFieldsValue({
        ...(parsed.matched_partner_id ? { supplier_id: parsed.matched_partner_id } : {}),
        description: `Mua hàng HĐ ${parsed.invoice_serial}-${parsed.invoice_no} (${parsed.seller.name})`,
      });
      void message.success(`Đã đọc HĐĐT ${parsed.invoice_serial}-${parsed.invoice_no}`);
    },
    onError: (err: Error) => void message.error(err.message),
  });

  const createMutation = useMutation({
    mutationFn: (values: { supplier_id: number; warehouse_id: number; description: string }) => {
      const missingItem = lines.some((l) => !l.item_id);
      if (missingItem) {
        return Promise.reject(new Error('Vui lòng chọn hàng hóa cho tất cả các dòng'));
      }
      return tradingApi.postPurchaseInvoice({
        supplier_id: values.supplier_id,
        warehouse_id: values.warehouse_id,
        posting_date: postingDate,
        lines: lines.map((l) => ({
          item_id: l.item_id as number,
          qty: l.qty.trim(),
          unit_cost: l.unit_cost.trim(),
        })),
        freight_cost: freightCost.trim() || '0',
        vat_rate: vatRate,
        description: values.description,
        idempotency_key: idempotencyKey,
        ...(parsedInvoice
          ? {
              invoice_serial: parsedInvoice.invoice_serial,
              invoice_no: parsedInvoice.invoice_no,
              invoice_date: parsedInvoice.invoice_date,
              partner_tax_code: parsedInvoice.seller.tax_code || undefined,
            }
          : {}),
      });
    },
    onSuccess: async (res) => {
      setPostedResult(res);
      setIdempotencyKey(`pinv-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`);
      await queryClient.invalidateQueries({ queryKey: ['trading', 'reconciliation'] });
      await queryClient.invalidateQueries({ queryKey: ['trading', 'purchases'] });
      await queryClient.invalidateQueries({ queryKey: ['treasury', 'ar-ap-summary'] });
      void message.success(`Đã ghi sổ hóa đơn mua hàng: ${res.voucher.voucher_number}`);
    },
    onError: (err: Error) => void message.error(err.message),
  });

  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Lập Hóa đơn Mua hàng Nhiều dòng (VAS 02 & Công nợ 331)</Typography.Title>}
      extra={
        <Space>
          <input
            ref={fileInputRef}
            type="file"
            accept=".xml,text/xml,application/xml"
            style={{ display: 'none' }}
            onChange={(e) => {
              const file = e.target.files?.[0];
              if (!file) return;
              void file
                .text()
                .then((txt) => parseXmlMutation.mutate(txt))
                .catch((err) => message.error((err as Error).message));
              e.target.value = '';
            }}
          />
          <Button
            icon={<UploadOutlined />}
            loading={parseXmlMutation.isPending}
            onClick={() => fileInputRef.current?.click()}
          >
            Nhập HĐĐT XML
          </Button>
          <Button onClick={onCancel}>Quay lại</Button>
        </Space>
      }
    >
      {parsedInvoice?.duplicate_voucher_number && (
        <Alert
          type="warning"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Cảnh báo trùng hóa đơn: ${parsedInvoice.invoice_serial}-${parsedInvoice.invoice_no} đã tồn tại ở chứng từ ${parsedInvoice.duplicate_voucher_number}`}
        />
      )}
      {parsedInvoice && !parsedInvoice.partner_matched && (
        <Alert
          type="info"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Chưa tìm thấy NCC có MST ${parsedInvoice.seller.tax_code} (${parsedInvoice.seller.name}). Vui lòng chọn hoặc tạo NCC.`}
        />
      )}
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
        <Alert type="error" showIcon style={{ marginBottom: 16 }} message={(createMutation.error as Error).message} />
      )}
      {postedResult && (
        <Alert
          type="success"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Đã ghi sổ chứng từ ${postedResult.voucher.voucher_number} (Kỳ ${postedResult.voucher.period_code})`}
          description={`Tổng giá trị nhập kho: ${postedResult.total_inventory_value ?? '—'} đ | Tổng phải trả 331: ${postedResult.total_payable ?? '—'} đ`}
        />
      )}
      <Form
        form={form}
        layout="vertical"
        style={{ maxWidth: 760 }}
        initialValues={{ description: 'Mua hàng nhập kho', idempotency_key: idempotencyKey }}
        onFinish={(values) => {
          if (previewTotal === null || previewTotal <= 0n) {
            void message.error('Số lượng và đơn giá phải hợp lệ (> 0)');
            return;
          }
          createMutation.mutate(values);
        }}
      >
        <Space style={{ width: '100%' }} size="middle" wrap>
          <Form.Item name="supplier_id" label="Nhà cung cấp" rules={[{ required: true, message: 'Chọn nhà cung cấp' }]} style={{ minWidth: 260 }}>
            <Select
              showSearch
              optionFilterProp="label"
              placeholder="Chọn nhà cung cấp..."
              options={suppliers.map((s) => ({ value: s.id, label: `${s.code} — ${s.name}` }))}
            />
          </Form.Item>
          <Form.Item name="warehouse_id" label="Kho nhập" rules={[{ required: true, message: 'Chọn kho' }]} style={{ minWidth: 220 }}>
            <Select
              placeholder="Chọn kho..."
              options={warehouses.map((w) => ({ value: w.id, label: `${w.code} — ${w.name}` }))}
            />
          </Form.Item>
          <Form.Item label="Ngày chứng từ" required>
            <Input type="date" value={postingDate} onChange={(e) => setPostingDate(e.target.value)} />
          </Form.Item>
        </Space>

        <Typography.Text strong style={{ display: 'block', marginBottom: 8 }}>
          Chi tiết hàng hóa ({lines.length} dòng)
        </Typography.Text>
        {lines.map((line, idx) => (
          <Space key={line.key} style={{ display: 'flex', marginBottom: 8 }} align="baseline" wrap>
            <Select
              showSearch
              optionFilterProp="label"
              placeholder={`Dòng ${idx + 1}: chọn hàng hóa...`}
              style={{ width: 280 }}
              value={line.item_id}
              onChange={(val) =>
                setLines((prev) => prev.map((r) => (r.key === line.key ? { ...r, item_id: val } : r)))
              }
              options={items.map((i) => ({ value: i.id, label: `${i.sku} — ${i.name} (${i.uom})` }))}
            />
            <InputNumber
              stringMode
              placeholder="Số lượng"
              value={line.qty}
              onChange={(v) =>
                setLines((prev) => prev.map((r) => (r.key === line.key ? { ...r, qty: v ?? '' } : r)))
              }
              style={{ width: 120 }}
            />
            <InputNumber
              stringMode
              placeholder="Đơn giá (VND)"
              value={line.unit_cost}
              onChange={(v) =>
                setLines((prev) => prev.map((r) => (r.key === line.key ? { ...r, unit_cost: v ?? '' } : r)))
              }
              style={{ width: 160 }}
            />
            <Button
              icon={<DeleteOutlined />}
              disabled={lines.length <= 1}
              onClick={() => setLines((prev) => prev.filter((r) => r.key !== line.key))}
            />
          </Space>
        ))}
        <Button
          type="dashed"
          icon={<PlusOutlined />}
          style={{ marginBottom: 16 }}
          onClick={() => {
            setLines((prev) => [...prev, { key: nextLineKey, qty: '1', unit_cost: '0' }]);
            setNextLineKey((k) => k + 1);
          }}
        >
          Thêm dòng hàng hóa
        </Button>

        <Space style={{ width: '100%' }} size="middle" wrap>
          <Form.Item label="Chi phí vận chuyển (phân bổ VAS 02)">
            <InputNumber stringMode value={freightCost} onChange={(v) => setFreightCost(v ?? '0')} style={{ width: 200 }} />
          </Form.Item>
          <Form.Item label="Thuế suất GTGT (%)">
            <Select
              value={vatRate}
              onChange={setVatRate}
              style={{ width: 120 }}
              options={[
                { value: '0', label: '0%' },
                { value: '5', label: '5%' },
                { value: '8', label: '8%' },
                { value: '10', label: '10%' },
              ]}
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
          Ước tính tổng thanh toán: {previewTotal !== null ? `${formatScaledDecimal(previewTotal)} đ` : 'Không hợp lệ'}
        </Typography.Paragraph>
        <Space>
          <Button
            type="primary"
            htmlType="submit"
            loading={createMutation.isPending}
            disabled={createMutation.isPending || (periods.length > 0 && periodStatus.state === 'CLOSED')}
          >
            Ghi sổ hóa đơn mua
          </Button>
          <Button onClick={onCancel}>Hủy</Button>
        </Space>
      </Form>
    </Card>
  );
}
