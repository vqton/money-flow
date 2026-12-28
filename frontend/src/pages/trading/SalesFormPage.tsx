import { useRef, useState } from 'react';
import { Alert, Button, Card, Form, Input, InputNumber, Select, Space, Typography, message } from 'antd';
import { UploadOutlined } from '@ant-design/icons';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import {
  mdmApi,
  tradingApi,
  type ParsedEInvoiceDto,
  type PeriodDto,
  type TradingSaleResult,
} from '../../api/client';
import { formatScaledDecimal, parseDecimalScaled, resolvePostingPeriodStatus } from '../gl/VoucherFormPage';

export interface SalesFormPageProps {
  periods?: PeriodDto[];
  onCancel: () => void;
  onSaved: () => void;
}

export function computeSalePreviewScaled(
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
  const revenue = (qty * unitPrice) / 10_000n;
  const vat = (revenue * vatRate) / 1_000_000n;
  return revenue + vat;
}

export function SalesFormPage({ periods = [], onCancel }: SalesFormPageProps) {
  const queryClient = useQueryClient();
  const [form] = Form.useForm();
  const fileInputRef = useRef<HTMLInputElement | null>(null);
  const [parsedInvoice, setParsedInvoice] = useState<ParsedEInvoiceDto | null>(null);
  const [postingDate, setPostingDate] = useState(() => new Date().toISOString().slice(0, 10));
  const [qty, setQty] = useState('1');
  const [unitPrice, setUnitPrice] = useState('0');
  const [vatRate, setVatRate] = useState('10');
  const [idempotencyKey, setIdempotencyKey] = useState(
    () => `sal-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`,
  );
  const [postedResult, setPostedResult] = useState<TradingSaleResult | null>(null);

  const customersQuery = useQuery({ queryKey: ['mdm', 'customers'], queryFn: mdmApi.listCustomers });
  const warehousesQuery = useQuery({ queryKey: ['mdm', 'warehouses'], queryFn: mdmApi.listWarehouses });
  const itemsQuery = useQuery({ queryKey: ['mdm', 'items'], queryFn: mdmApi.listItems });
  const customers = customersQuery.data ?? [];
  const warehouses = warehousesQuery.data ?? [];
  const items = itemsQuery.data ?? [];
  const masterDataError = customersQuery.error ?? warehousesQuery.error ?? itemsQuery.error;

  const periodStatus = resolvePostingPeriodStatus(postingDate, periods);
  const previewTotal = computeSalePreviewScaled(qty, unitPrice, vatRate);

  const parseXmlMutation = useMutation({
    mutationFn: (xmlContent: string) => tradingApi.parseEInvoiceXml('OUTPUT', xmlContent),
    onSuccess: (parsed) => {
      setParsedInvoice(parsed);
      setPostingDate(parsed.invoice_date);
      const firstLine = parsed.lines[0];
      if (firstLine) {
        setQty(firstLine.qty || '1');
        setUnitPrice(firstLine.unit_price || '0');
        if (firstLine.vat_rate === '0.10') setVatRate('10');
        else if (firstLine.vat_rate === '0.08') setVatRate('8');
        else if (firstLine.vat_rate === '0.05') setVatRate('5');
        else if (firstLine.vat_rate === '0' || firstLine.vat_rate === 'KCT') setVatRate('0');
      }
      form.setFieldsValue({
        ...(parsed.matched_partner_id ? { customer_id: parsed.matched_partner_id } : {}),
        description: `Bán hàng HĐ ${parsed.invoice_serial}-${parsed.invoice_no} (${parsed.buyer.name})`,
      });
      if (parsed.lines.length > 1) {
        void message.warning(
          `Hóa đơn có ${parsed.lines.length} dòng; biểu mẫu bán hàng hiện điền dòng 1 (${parsed.lines[0].item_name}).`,
        );
      }
      void message.success(`Đã đọc HĐĐT ${parsed.invoice_serial}-${parsed.invoice_no}`);
    },
    onError: (err: Error) => void message.error(err.message),
  });

  const createMutation = useMutation({
    mutationFn: (values: {
      customer_id: number;
      warehouse_id: number;
      item_id: number;
      description: string;
    }) =>
      tradingApi.createSale({
        customer_id: values.customer_id,
        warehouse_id: values.warehouse_id,
        item_id: values.item_id,
        posting_date: postingDate,
        qty: qty.trim(),
        unit_price: unitPrice.trim(),
        vat_rate: vatRate,
        description: values.description,
        idempotency_key: idempotencyKey,
        ...(parsedInvoice
          ? {
              invoice_serial: parsedInvoice.invoice_serial,
              invoice_no: parsedInvoice.invoice_no,
              invoice_date: parsedInvoice.invoice_date,
              partner_tax_code: parsedInvoice.buyer.tax_code || undefined,
            }
          : {}),
      }),
    onSuccess: async (res) => {
      setPostedResult(res);
      setIdempotencyKey(`sal-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`);
      await queryClient.invalidateQueries({ queryKey: ['trading', 'reconciliation'] });
      await queryClient.invalidateQueries({ queryKey: ['treasury', 'ar-ap-summary'] });
      void message.success(`Đã ghi sổ bán hàng: ${res.voucher.voucher_number}`);
    },
    onError: (err: Error) => void message.error(err.message),
  });

  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Lập Hóa đơn Bán hàng (Doanh thu 511, Giá vốn 632 & Phải thu 131)</Typography.Title>}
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
          message={`Chưa tìm thấy KH có MST ${parsedInvoice.buyer.tax_code} (${parsedInvoice.buyer.name}). Vui lòng chọn hoặc tạo KH.`}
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
          description={`Phải thu 131: ${postedResult.total_receivable ?? '—'} đ | Giá vốn (632): ${postedResult.cogs ?? '—'} đ`}
        />
      )}
      <Form
        form={form}
        layout="vertical"
        style={{ maxWidth: 560 }}
        initialValues={{ description: 'Bán hàng hóa', idempotency_key: idempotencyKey }}
        onFinish={(values) => {
          if (previewTotal === null || previewTotal <= 0n) {
            void message.error('Số lượng và đơn giá bán phải > 0');
            return;
          }
          createMutation.mutate(values);
        }}
      >
        <Form.Item name="customer_id" label="Khách hàng" rules={[{ required: true, message: 'Chọn khách hàng' }]}>
          <Select
            showSearch
            optionFilterProp="label"
            placeholder="Chọn khách hàng..."
            options={customers.map((c) => ({ value: c.id, label: `${c.code} — ${c.name}` }))}
          />
        </Form.Item>
        <Form.Item name="warehouse_id" label="Kho xuất" rules={[{ required: true, message: 'Chọn kho xuất' }]}>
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
            <InputNumber stringMode value={qty} onChange={(v) => setQty(v ?? '')} style={{ width: 160 }} />
          </Form.Item>
          <Form.Item label="Đơn giá bán (VND)" required>
            <InputNumber stringMode value={unitPrice} onChange={(v) => setUnitPrice(v ?? '')} style={{ width: 200 }} />
          </Form.Item>
        </Space>
        <Form.Item label="Thuế suất GTGT (%)">
          <Select
            value={vatRate}
            onChange={setVatRate}
            options={[
              { value: '0', label: '0%' },
              { value: '5', label: '5%' },
              { value: '8', label: '8%' },
              { value: '10', label: '10%' },
            ]}
          />
        </Form.Item>
        <Form.Item name="description" label="Diễn giải" rules={[{ required: true }]}>
          <Input />
        </Form.Item>
        <Form.Item name="idempotency_key" label="Mã chống trùng (Idempotency Key)" rules={[{ required: true }]}>
          <Input readOnly />
        </Form.Item>
        <Typography.Paragraph strong>
          Ước tính phải thu (131): {previewTotal !== null ? `${formatScaledDecimal(previewTotal)} đ` : 'Không hợp lệ'}
        </Typography.Paragraph>
        <Space>
          <Button
            type="primary"
            htmlType="submit"
            loading={createMutation.isPending}
            disabled={createMutation.isPending || (periods.length > 0 && periodStatus.state === 'CLOSED')}
          >
            Ghi sổ bán hàng
          </Button>
          <Button onClick={onCancel}>Hủy</Button>
        </Space>
      </Form>
    </Card>
  );
}
