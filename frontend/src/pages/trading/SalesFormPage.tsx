import { useMemo, useRef, useState } from 'react';
import {
  Alert,
  Button,
  Card,
  Col,
  DatePicker,
  Form,
  Input,
  Radio,
  Row,
  Select,
  Space,
  Statistic,
  Table,
  Tabs,
  Tag,
  Typography,
  message,
} from 'antd';
import {
  DeleteOutlined,
  FileTextOutlined,
  PlusOutlined,
  UploadOutlined,
} from '@ant-design/icons';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import dayjs from 'dayjs';
import {
  mdmApi,
  setupApi,
  tradingApi,
  type ParsedEInvoiceDto,
  type PeriodDto,
  type SaleInvoiceResult,
  type ServicePaymentMode,
} from '../../api/client';
import {
  formatScaledDecimal,
  parseDecimalScaled,
  resolvePostingPeriodStatus,
} from '../gl/VoucherFormPage';

export interface SalesFormPageProps {
  periods?: PeriodDto[];
  onCancel: () => void;
  onSaved: () => void;
}

export interface SaleInvoiceLineDraft {
  key: number;
  _rowKey?: string;
  item_id?: number;
  qty: string;
  unit_price: string;
  revenue_account_code: string;
  vat_rate: string;
  vat_override?: string;
}

export interface SaleLinesPreviewScaled {
  subtotalScaled: bigint;
  vatScaled: bigint;
  grandTotalScaled: bigint;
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

export function computeSaleLineRevenueFormatted(qtyStr: string, unitPriceStr: string): string {
  const q = parseDecimalScaled(qtyStr);
  const u = parseDecimalScaled(unitPriceStr);
  if (q === null || u === null || q <= 0n || u < 0n) return '0';
  return formatScaledDecimal((q * u) / 10_000n);
}

export function computeSaleLineVatScaled(line: SaleInvoiceLineDraft): bigint {
  const q = parseDecimalScaled(line.qty);
  const u = parseDecimalScaled(line.unit_price);
  if (q === null || u === null || q <= 0n || u < 0n) return 0n;
  if (line.vat_override !== undefined && line.vat_override.trim() !== '') {
    const ov = parseDecimalScaled(line.vat_override);
    if (ov !== null && ov >= 0n) return ov;
  }
  const rev = (q * u) / 10_000n;
  if (line.vat_rate === 'KCT' || line.vat_rate === '0' || line.vat_rate === '') return 0n;
  const rate = parseDecimalScaled(line.vat_rate);
  if (rate === null || rate <= 0n) return 0n;
  const raw = (rev * rate) / 1_000_000n;
  const rem = raw % 10_000n;
  const base = raw - rem;
  const isOddUnit = (base / 10_000n) % 2n !== 0n;
  return rem > 5_000n || (rem === 5_000n && isOddUnit) ? base + 10_000n : base;
}

export function computeSaleInvoicePreview(lines: SaleInvoiceLineDraft[]): SaleLinesPreviewScaled {
  let subtotalScaled = 0n;
  let vatScaled = 0n;
  for (const line of lines) {
    const q = parseDecimalScaled(line.qty);
    const u = parseDecimalScaled(line.unit_price);
    if (q !== null && u !== null && q > 0n && u >= 0n) {
      subtotalScaled += (q * u) / 10_000n;
      vatScaled += computeSaleLineVatScaled(line);
    }
  }
  return {
    subtotalScaled,
    vatScaled,
    grandTotalScaled: subtotalScaled + vatScaled,
  };
}

export function mapParsedEInvoiceToSaleLines(
  parsed: ParsedEInvoiceDto,
  defaultRevenueAccount = '5111',
): SaleInvoiceLineDraft[] {
  return parsed.lines.map((l, idx) => {
    let vatRate = '10';
    if (l.vat_rate === '0.10' || l.vat_rate === '10') vatRate = '10';
    else if (l.vat_rate === '0.08' || l.vat_rate === '8') vatRate = '8';
    else if (l.vat_rate === '0.05' || l.vat_rate === '5') vatRate = '5';
    else if (l.vat_rate === 'KCT') vatRate = 'KCT';
    else if (l.vat_rate === '0') vatRate = '0';

    return {
      key: idx + 1,
      _rowKey: `sinv-line-${idx + 1}`,
      qty: l.qty || '1',
      unit_price: l.unit_price || '0',
      revenue_account_code: defaultRevenueAccount,
      vat_rate: vatRate,
      vat_override: l.vat_amount && l.vat_amount !== '0' ? l.vat_amount : undefined,
    };
  });
}

export function SalesFormPage({ periods = [], onCancel }: SalesFormPageProps) {
  const queryClient = useQueryClient();
  const [form] = Form.useForm();
  const fileInputRef = useRef<HTMLInputElement | null>(null);
  const [parsedInvoice, setParsedInvoice] = useState<ParsedEInvoiceDto | null>(null);
  const [postingDate, setPostingDate] = useState(() => new Date().toISOString().slice(0, 10));
  const [dueDate, setDueDate] = useState('');
  const [paymentMode, setPaymentMode] = useState<ServicePaymentMode>('CREDIT');
  const [cashAccountCode, setCashAccountCode] = useState('1111');
  const [lines, setLines] = useState<SaleInvoiceLineDraft[]>([
    {
      key: 1,
      _rowKey: 'sinv-line-1',
      qty: '1',
      unit_price: '0',
      revenue_account_code: '5111',
      vat_rate: '10',
    },
  ]);
  const [nextLineKey, setNextLineKey] = useState(2);
  const [invoiceSerial, setInvoiceSerial] = useState('');
  const [invoiceNo, setInvoiceNo] = useState('');
  const [invoiceDate, setInvoiceDate] = useState('');
  const [partnerTaxCode, setPartnerTaxCode] = useState('');
  const [idempotencyKey, setIdempotencyKey] = useState(
    () => `sinv-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`,
  );
  const [postedResult, setPostedResult] = useState<SaleInvoiceResult | null>(null);

  const customersQuery = useQuery({
    queryKey: ['mdm', 'customers'],
    queryFn: mdmApi.listCustomers,
    retry: false,
  });
  const warehousesQuery = useQuery({
    queryKey: ['mdm', 'warehouses'],
    queryFn: mdmApi.listWarehouses,
    retry: false,
  });
  const itemsQuery = useQuery({
    queryKey: ['mdm', 'items'],
    queryFn: mdmApi.listItems,
    retry: false,
  });
  const accountsQuery = useQuery({
    queryKey: ['accounting', 'accounts'],
    queryFn: setupApi.listAccounts,
    retry: false,
  });

  const customers = customersQuery.data ?? [];
  const warehouses = warehousesQuery.data ?? [];
  const items = itemsQuery.data ?? [];
  const detailAccounts = useMemo(
    () => (accountsQuery.data ?? []).filter((a) => a.is_active && a.is_detail),
    [accountsQuery.data],
  );
  const defaultRevenueAccount = useMemo(() => {
    const preferred = ['5111', '5112', '5113', '5118'];
    for (const code of preferred) {
      if (detailAccounts.some((a) => a.account_code === code)) return code;
    }
    return detailAccounts.find((a) => a.account_code.startsWith('511'))?.account_code ?? '5111';
  }, [detailAccounts]);
  const defaultVatOutputAccount = useMemo(() => {
    const preferred = ['33311', '3331'];
    for (const code of preferred) {
      if (detailAccounts.some((a) => a.account_code === code)) return code;
    }
    return '3331';
  }, [detailAccounts]);
  const cashBankAccounts = useMemo(
    () =>
      detailAccounts.filter((a) =>
        paymentMode === 'CASH'
          ? a.account_code.startsWith('111')
          : a.account_code.startsWith('112'),
      ),
    [detailAccounts, paymentMode],
  );
  const masterDataError =
    customersQuery.error ?? warehousesQuery.error ?? itemsQuery.error ?? accountsQuery.error;

  const periodStatus = resolvePostingPeriodStatus(postingDate, periods);
  const preview = computeSaleInvoicePreview(lines);

  const parseXmlMutation = useMutation({
    mutationFn: (xmlContent: string) => tradingApi.parseEInvoiceXml('OUTPUT', xmlContent),
    onSuccess: (parsed) => {
      setParsedInvoice(parsed);
      setPostingDate(parsed.invoice_date);
      setInvoiceSerial(parsed.invoice_serial);
      setInvoiceNo(parsed.invoice_no);
      setInvoiceDate(parsed.invoice_date);
      setPartnerTaxCode(parsed.buyer.tax_code || '');
      if (parsed.lines.length > 0) {
        const mapped = mapParsedEInvoiceToSaleLines(parsed, defaultRevenueAccount);
        setLines(mapped);
        setNextLineKey(mapped.length + 1);
      }
      form.setFieldsValue({
        ...(parsed.matched_partner_id ? { customer_id: parsed.matched_partner_id } : {}),
        description: `Bán hàng HĐ ${parsed.invoice_serial}-${parsed.invoice_no} (${parsed.buyer.name})`,
      });
      void message.success(`Đã đọc HĐĐT ${parsed.invoice_serial}-${parsed.invoice_no}`);
    },
    onError: (err: Error) => void message.error(err.message),
  });

  const createMutation = useMutation({
    mutationFn: (values: { customer_id: number; warehouse_id: number; description: string }) => {
      if (lines.some((l) => !l.item_id)) {
        return Promise.reject(new Error('Vui lòng chọn hàng hóa cho tất cả các dòng'));
      }
      return tradingApi.postSaleInvoice({
        customer_id: values.customer_id,
        warehouse_id: values.warehouse_id,
        posting_date: postingDate,
        payment_mode: paymentMode,
        ...(paymentMode !== 'CREDIT' ? { cash_account_code: cashAccountCode } : {}),
        ...(paymentMode === 'CREDIT' && dueDate.trim() ? { due_date: dueDate.trim() } : {}),
        description: values.description,
        idempotency_key: idempotencyKey,
        lines: lines.map((l) => ({
          item_id: l.item_id as number,
          qty: l.qty.trim(),
          unit_price: l.unit_price.trim(),
          revenue_account_code: l.revenue_account_code.trim() || defaultRevenueAccount,
          ...(l.vat_rate !== 'KCT' ? { vat_rate: l.vat_rate } : {}),
          ...(l.vat_override !== undefined && l.vat_override.trim() !== ''
            ? { vat_amount: l.vat_override.trim() }
            : {}),
          vat_account_code: defaultVatOutputAccount,
        })),
        ...(invoiceSerial.trim() ? { invoice_serial: invoiceSerial.trim() } : {}),
        ...(invoiceNo.trim() ? { invoice_no: invoiceNo.trim() } : {}),
        ...(invoiceDate.trim() ? { invoice_date: invoiceDate.trim() } : {}),
        ...(partnerTaxCode.trim() ? { partner_tax_code: partnerTaxCode.trim() } : {}),
      });
    },
    onSuccess: async (res) => {
      setPostedResult(res);
      const nextKey = `sinv-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`;
      setIdempotencyKey(nextKey);
      form.setFieldValue('idempotency_key', nextKey);
      await queryClient.invalidateQueries({ queryKey: ['trading', 'reconciliation'] });
      await queryClient.invalidateQueries({ queryKey: ['trading', 'sales'] });
      await queryClient.invalidateQueries({ queryKey: ['treasury', 'ar-ap-summary'] });
      await queryClient.invalidateQueries({ queryKey: ['accounting', 'vouchers'] });
      void message.success(`Đã ghi sổ hóa đơn bán hàng: ${res.voucher.voucher_number}`);
    },
    onError: (err: Error) => void message.error(err.message),
  });

  const tableRows = lines.map((l) => ({
    ...l,
    _rowKey: l._rowKey ?? `sinv-line-${l.key}`,
  }));

  return (
    <Card
      styles={{
        header: { flexWrap: 'wrap', gap: 8 },
        title: { flex: '1 1 auto', overflow: 'visible', whiteSpace: 'normal' },
      }}
      title={
        <Space wrap>
          <Typography.Title level={4} style={{ margin: 0 }}>
            Lập Hóa đơn Bán hàng (5111 / 3331 &amp; Xuất kho 632/156)
          </Typography.Title>
          {periodStatus.state === 'OPEN' && (
            <Tag color="green">Kỳ {periodStatus.periodCode}: Đang mở</Tag>
          )}
          {periodStatus.state === 'CLOSED' && (
            <Tag color="red">Kỳ {periodStatus.periodCode}: Đã khóa</Tag>
          )}
        </Space>
      }
      extra={<Button onClick={onCancel}>Quay lại</Button>}
    >
      {/* XML E-Invoice Quick Import Bar */}
      <div
        style={{
          marginBottom: 16,
          padding: '10px 14px',
          borderRadius: 8,
          background: '#f8fafc',
          border: '1px dashed #cbd5e1',
          display: 'flex',
          flexWrap: 'wrap',
          alignItems: 'center',
          justifyContent: 'space-between',
          gap: 12,
        }}
      >
        <Space wrap>
          <FileTextOutlined style={{ color: '#4f46e5' }} />
          <Typography.Text strong>Nạp từ XML HĐĐT Đầu ra (NĐ 123 / TT78):</Typography.Text>
          {parsedInvoice && (
            <Tag color="geekblue">
              HĐ {parsedInvoice.invoice_serial}-{parsedInvoice.invoice_no}
            </Tag>
          )}
        </Space>
        <div>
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
                .finally(() => {
                  if (fileInputRef.current) fileInputRef.current.value = '';
                });
            }}
          />
          <Button
            icon={<UploadOutlined />}
            loading={parseXmlMutation.isPending}
            onClick={() => fileInputRef.current?.click()}
          >
            Chọn file XML HĐĐT...
          </Button>
        </div>
      </div>

      {masterDataError && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Không tải được danh mục: ${(masterDataError as Error).message}`}
        />
      )}

      {periodStatus.state === 'CLOSED' && (
        <Alert
          type="warning"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Kỳ kế toán ${periodStatus.periodCode} đã khóa — hệ thống sẽ từ chối ghi sổ chứng từ mới.`}
        />
      )}

      {periodStatus.state === 'UNMATCHED' && (
        <Alert
          type="warning"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Không có kỳ kế toán nào bao phủ ngày ${postingDate} — vui lòng tạo/mở kỳ trước khi ghi sổ.`}
        />
      )}

      {(createMutation.isError || parseXmlMutation.isError) && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 16 }}
          message={((createMutation.error ?? parseXmlMutation.error) as Error)?.message ?? 'Lỗi xử lý chứng từ'}
        />
      )}

      {parsedInvoice && !parsedInvoice.partner_matched && (
        <Alert
          type="warning"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Chưa tìm thấy Khách hàng theo MST ${parsedInvoice.buyer.tax_code || '(trống)'} (${parsedInvoice.buyer.name}) — vui lòng chọn KH thủ công.`}
        />
      )}

      {postedResult && (
        <Alert
          type="success"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Đã ghi sổ ${postedResult.voucher.voucher_number} — Tổng thanh toán ${postedResult.grand_total} VND (Giá vốn: ${postedResult.total_cogs} VND, Công nợ 131: ${postedResult.ar_open_amount} VND)`}
        />
      )}

      <Form
        form={form}
        layout="vertical"
        initialValues={{ description: 'Bán hàng hóa', idempotency_key: idempotencyKey }}
        onFinish={(vals) => createMutation.mutate(vals)}
      >
        <Row gutter={16}>
          <Col xs={24} md={8}>
            <Form.Item
              name="customer_id"
              label="Khách hàng"
              rules={[{ required: true, message: 'Chọn khách hàng' }]}
            >
              <Select
                showSearch
                optionFilterProp="label"
                loading={customersQuery.isLoading}
                placeholder="Chọn khách hàng..."
                options={customers.map((c) => ({
                  value: c.id,
                  label: `${c.code} - ${c.name}${c.tax_code ? ` (MST ${c.tax_code})` : ''}`,
                }))}
              />
            </Form.Item>
          </Col>
          <Col xs={24} md={8}>
            <Form.Item
              name="warehouse_id"
              label="Kho xuất hàng"
              rules={[{ required: true, message: 'Chọn kho xuất' }]}
            >
              <Select
                showSearch
                optionFilterProp="label"
                loading={warehousesQuery.isLoading}
                placeholder="Chọn kho xuất..."
                options={warehouses.map((w) => ({
                  value: w.id,
                  label: `${w.code} - ${w.name}`,
                }))}
              />
            </Form.Item>
          </Col>
          <Col xs={24} md={8}>
            <Form.Item label="Ngày hạch toán" required>
              <DatePicker
                style={{ width: '100%' }}
                value={dayjs(postingDate)}
                format="DD/MM/YYYY"
                allowClear={false}
                onChange={(d) => {
                  if (d) setPostingDate(d.format('YYYY-MM-DD'));
                }}
              />
            </Form.Item>
          </Col>
        </Row>

        <Row gutter={16}>
          <Col xs={24} md={12}>
            <Form.Item label="Hình thức thu tiền">
              <Radio.Group
                value={paymentMode}
                onChange={(e) => {
                  const mode = e.target.value as ServicePaymentMode;
                  setPaymentMode(mode);
                  if (mode === 'CASH') setCashAccountCode('1111');
                  if (mode === 'BANK') setCashAccountCode('1121');
                }}
              >
                <Radio.Button value="CREDIT">Chưa thu tiền (131)</Radio.Button>
                <Radio.Button value="CASH">Tiền mặt (1111)</Radio.Button>
                <Radio.Button value="BANK">Ngân hàng (1121)</Radio.Button>
              </Radio.Group>
            </Form.Item>
          </Col>
          {paymentMode !== 'CREDIT' && (
            <Col xs={24} md={8}>
              <Form.Item label="Tài khoản tiền thu">
                <Select
                  showSearch
                  optionFilterProp="label"
                  value={cashAccountCode}
                  onChange={(v) => setCashAccountCode(v)}
                  options={(cashBankAccounts.length > 0
                    ? cashBankAccounts
                    : [
                        {
                          account_code: paymentMode === 'CASH' ? '1111' : '1121',
                          name_vi:
                            paymentMode === 'CASH' ? 'Tiền Việt Nam' : 'Tiền gửi NH VND',
                        },
                      ]
                  ).map((a) => ({
                    value: a.account_code,
                    label: `${a.account_code} - ${a.name_vi}`,
                  }))}
                />
              </Form.Item>
            </Col>
          )}
        </Row>

        <Tabs
          defaultActiveKey="items"
          items={[
            {
              key: 'items',
              label: '1. Hàng tiền & Xuất kho',
              children: (
                <>
                  <Table
                    size="small"
                    pagination={false}
                    rowKey="_rowKey"
                    dataSource={tableRows}
                    scroll={{ x: 1020 }}
                    columns={[
                      {
                        title: '#',
                        width: 44,
                        render: (_v, _r, idx) => idx + 1,
                      },
                      {
                        title: 'Hàng hóa (SKU)',
                        width: 220,
                        render: (_v, rec) => (
                          <Select
                            style={{ width: '100%' }}
                            showSearch
                            optionFilterProp="label"
                            loading={itemsQuery.isLoading}
                            placeholder="Chọn hàng hóa..."
                            value={rec.item_id}
                            onChange={(val) =>
                              setLines((prev) =>
                                prev.map((l) => (l.key === rec.key ? { ...l, item_id: val } : l)),
                              )
                            }
                            options={items.map((it) => ({
                              value: it.id,
                              label: `${it.sku} - ${it.name} (${it.uom})`,
                            }))}
                          />
                        ),
                      },
                      {
                        title: 'SL',
                        width: 90,
                        render: (_v, rec) => (
                          <Input
                            value={rec.qty}
                            style={{ textAlign: 'right', fontVariantNumeric: 'tabular-nums' }}
                            onChange={(e) => {
                              const val = e.target.value;
                              setLines((prev) =>
                                prev.map((l) =>
                                  l.key === rec.key
                                    ? { ...l, qty: val, vat_override: undefined }
                                    : l,
                                ),
                              );
                            }}
                          />
                        ),
                      },
                      {
                        title: 'Đơn giá bán',
                        width: 135,
                        render: (_v, rec) => (
                          <Input
                            value={rec.unit_price}
                            style={{ textAlign: 'right', fontVariantNumeric: 'tabular-nums' }}
                            onChange={(e) => {
                              const val = e.target.value;
                              setLines((prev) =>
                                prev.map((l) =>
                                  l.key === rec.key
                                    ? { ...l, unit_price: val, vat_override: undefined }
                                    : l,
                                ),
                              );
                            }}
                          />
                        ),
                      },
                      {
                        title: 'Thành tiền',
                        width: 130,
                        align: 'right',
                        render: (_v, rec) =>
                          computeSaleLineRevenueFormatted(rec.qty, rec.unit_price),
                      },
                      {
                        title: 'VAT (%)',
                        width: 100,
                        render: (_v, rec) => (
                          <Select
                            style={{ width: '100%' }}
                            value={rec.vat_rate}
                            onChange={(val) =>
                              setLines((prev) =>
                                prev.map((l) =>
                                  l.key === rec.key
                                    ? { ...l, vat_rate: val, vat_override: undefined }
                                    : l,
                                ),
                              )
                            }
                            options={[
                              { value: '10', label: '10%' },
                              { value: '8', label: '8%' },
                              { value: '5', label: '5%' },
                              { value: '0', label: '0%' },
                              { value: 'KCT', label: 'KCT' },
                            ]}
                          />
                        ),
                      },
                      {
                        title: 'Tiền thuế',
                        width: 120,
                        align: 'right',
                        render: (_v, rec) =>
                          formatScaledDecimal(computeSaleLineVatScaled(rec)),
                      },
                      {
                        title: 'TK DT',
                        width: 120,
                        render: (_v, rec) => (
                          <Select
                            style={{ width: '100%' }}
                            showSearch
                            optionFilterProp="label"
                            value={rec.revenue_account_code}
                            onChange={(val) =>
                              setLines((prev) =>
                                prev.map((l) =>
                                  l.key === rec.key ? { ...l, revenue_account_code: val } : l,
                                ),
                              )
                            }
                            options={detailAccounts
                              .filter((a) => a.account_code.startsWith('511'))
                              .map((a) => ({
                                value: a.account_code,
                                label: `${a.account_code} - ${a.name_vi}`,
                              }))}
                          />
                        ),
                      },
                      {
                        title: '',
                        width: 44,
                        render: (_v, rec) => (
                          <Button
                            type="text"
                            danger
                            icon={<DeleteOutlined />}
                            disabled={lines.length <= 1}
                            onClick={() =>
                              setLines((prev) => prev.filter((l) => l.key !== rec.key))
                            }
                          />
                        ),
                      },
                    ]}
                  />
                  <Button
                    type="dashed"
                    icon={<PlusOutlined />}
                    style={{ marginTop: 12 }}
                    onClick={() => {
                      const k = nextLineKey;
                      setNextLineKey((n) => n + 1);
                      setLines((prev) => [
                        ...prev,
                        {
                          key: k,
                          _rowKey: `sinv-line-${k}`,
                          qty: '1',
                          unit_price: '0',
                          revenue_account_code: defaultRevenueAccount,
                          vat_rate: '10',
                        },
                      ]);
                    }}
                  >
                    Thêm dòng hàng hóa
                  </Button>
                </>
              ),
            },
            {
              key: 'einvoice',
              label: '2. Hóa đơn GTGT & XML HĐĐT',
              children: (
                <Row gutter={16}>
                  <Col xs={24} md={6}>
                    <Form.Item label="Ký hiệu hóa đơn">
                      <Input
                        placeholder="VD: 1C26TAA"
                        value={invoiceSerial}
                        onChange={(e) => setInvoiceSerial(e.target.value)}
                      />
                    </Form.Item>
                  </Col>
                  <Col xs={24} md={6}>
                    <Form.Item label="Số hóa đơn">
                      <Input
                        placeholder="VD: 0000046"
                        value={invoiceNo}
                        onChange={(e) => setInvoiceNo(e.target.value)}
                      />
                    </Form.Item>
                  </Col>
                  <Col xs={24} md={6}>
                    <Form.Item label="Ngày hóa đơn">
                      <DatePicker
                        style={{ width: '100%' }}
                        value={invoiceDate ? dayjs(invoiceDate) : null}
                        format="DD/MM/YYYY"
                        onChange={(d) => setInvoiceDate(d ? d.format('YYYY-MM-DD') : '')}
                      />
                    </Form.Item>
                  </Col>
                  <Col xs={24} md={6}>
                    <Form.Item label="MST khách hàng">
                      <Input
                        placeholder="Mã số thuế"
                        value={partnerTaxCode}
                        onChange={(e) => setPartnerTaxCode(e.target.value)}
                      />
                    </Form.Item>
                  </Col>
                </Row>
              ),
            },
            {
              key: 'notes',
              label: '3. Diễn giải & Tham chiếu',
              children: (
                <Row gutter={16}>
                  <Col xs={24} md={12}>
                    <Form.Item
                      name="description"
                      label="Diễn giải chung"
                      rules={[{ required: true, message: 'Nhập diễn giải chứng từ' }]}
                    >
                      <Input />
                    </Form.Item>
                  </Col>
                  <Col xs={24} md={6}>
                    <Form.Item label="Hạn thu tiền (nếu ghi nợ 131)">
                      <DatePicker
                        style={{ width: '100%' }}
                        disabled={paymentMode !== 'CREDIT'}
                        value={dueDate ? dayjs(dueDate) : null}
                        format="DD/MM/YYYY"
                        onChange={(d) => setDueDate(d ? d.format('YYYY-MM-DD') : '')}
                      />
                    </Form.Item>
                  </Col>
                  <Col xs={24} md={6}>
                    <Form.Item label="Mã chống trùng (Idempotency Key)">
                      <Input value={idempotencyKey} disabled />
                    </Form.Item>
                  </Col>
                </Row>
              ),
            },
          ]}
        />

        <Row
          gutter={16}
          style={{
            marginTop: 20,
            padding: 16,
            borderRadius: 8,
            background: '#f8fafc',
            border: '1px solid #e2e8f0',
          }}
        >
          <Col xs={24} md={8}>
            <Statistic
              title="Doanh thu chưa thuế (5111)"
              value={formatScaledDecimal(preview.subtotalScaled)}
              suffix="VND"
              formatter={(v) => String(v)}
            />
          </Col>
          <Col xs={24} md={8}>
            <Statistic
              title={`Thuế GTGT đầu ra (${defaultVatOutputAccount})`}
              value={formatScaledDecimal(preview.vatScaled)}
              suffix="VND"
              formatter={(v) => String(v)}
            />
          </Col>
          <Col xs={24} md={8}>
            <Statistic
              title={
                paymentMode === 'CREDIT'
                  ? 'Tổng phải thu KH (131)'
                  : `Tổng thu ngay (${cashAccountCode})`
              }
              value={formatScaledDecimal(preview.grandTotalScaled)}
              suffix="VND"
              formatter={(v) => String(v)}
            />
          </Col>
        </Row>

        <Space style={{ marginTop: 20 }}>
          <Button
            type="primary"
            htmlType="submit"
            loading={createMutation.isPending}
            disabled={periodStatus.state !== 'OPEN'}
          >
            Ghi sổ Hóa đơn Bán hàng
          </Button>
          <Button onClick={onCancel}>Hủy</Button>
        </Space>
      </Form>
    </Card>
  );
}
