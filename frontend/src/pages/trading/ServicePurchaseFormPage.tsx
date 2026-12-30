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
  type ServicePaymentMode,
  type ServicePurchaseResult,
} from '../../api/client';
import {
  formatScaledDecimal,
  parseDecimalScaled,
  resolvePostingPeriodStatus,
} from '../gl/VoucherFormPage';

export interface ServicePurchaseFormPageProps {
  periods?: PeriodDto[];
  onCancel: () => void;
  onSaved: () => void;
}

export interface ServicePurchaseLineDraft {
  key: number;
  _rowKey?: string;
  description: string;
  debit_account_code: string;
  amount: string;
  vat_rate: string;
  vat_override?: string;
}

export interface ServicePurchasePreviewScaled {
  subtotalScaled: bigint;
  vatScaled: bigint;
  grandTotalScaled: bigint;
}

export function computeServiceLineVatScaled(
  amountStr: string,
  vatRateStr: string,
  vatOverrideStr?: string,
): bigint {
  if (vatOverrideStr !== undefined && vatOverrideStr.trim() !== '') {
    const ov = parseDecimalScaled(vatOverrideStr);
    if (ov !== null && ov >= 0n) return ov;
  }
  const amt = parseDecimalScaled(amountStr);
  if (amt === null || amt <= 0n) return 0n;
  if (vatRateStr === 'KCT' || vatRateStr === '0' || vatRateStr === '') return 0n;
  const rate = parseDecimalScaled(vatRateStr);
  if (rate === null || rate <= 0n) return 0n;
  // Both amt and rate are scaled by 10_000n, so divide by (100n * 10_000n) = 1_000_000n
  // Match backend Decimal::round_dp(0) (MidpointNearestEven)
  const raw = (amt * rate) / 1_000_000n;
  const rem = raw % 10_000n;
  const base = raw - rem;
  const isOddUnit = (base / 10_000n) % 2n !== 0n;
  return rem > 5_000n || (rem === 5_000n && isOddUnit) ? base + 10_000n : base;
}

export function computeServicePurchasePreviewScaled(
  lines: ServicePurchaseLineDraft[],
): ServicePurchasePreviewScaled {
  let subtotalScaled = 0n;
  let vatScaled = 0n;
  for (const line of lines) {
    const amt = parseDecimalScaled(line.amount);
    if (amt !== null && amt > 0n) {
      subtotalScaled += amt;
      vatScaled += computeServiceLineVatScaled(line.amount, line.vat_rate, line.vat_override);
    }
  }
  return {
    subtotalScaled,
    vatScaled,
    grandTotalScaled: subtotalScaled + vatScaled,
  };
}

export function mapParsedEInvoiceToServiceLines(
  parsed: ParsedEInvoiceDto,
  defaultDebitAccount = '642',
): ServicePurchaseLineDraft[] {
  return parsed.lines.map((l, idx) => {
    let vatRate = '10';
    if (l.vat_rate === '0.10' || l.vat_rate === '10') vatRate = '10';
    else if (l.vat_rate === '0.08' || l.vat_rate === '8') vatRate = '8';
    else if (l.vat_rate === '0.05' || l.vat_rate === '5') vatRate = '5';
    else if (l.vat_rate === 'KCT') vatRate = 'KCT';
    else if (l.vat_rate === '0') vatRate = '0';

    return {
      key: idx + 1,
      _rowKey: `svc-line-${idx + 1}`,
      description: l.item_name || 'Chi phí dịch vụ',
      debit_account_code: defaultDebitAccount,
      amount: l.net_amount || '0',
      vat_rate: vatRate,
      vat_override: l.vat_amount && l.vat_amount !== '0' ? l.vat_amount : undefined,
    };
  });
}

export function ServicePurchaseFormPage({
  periods = [],
  onCancel,
}: ServicePurchaseFormPageProps) {
  const queryClient = useQueryClient();
  const [form] = Form.useForm();
  const fileInputRef = useRef<HTMLInputElement | null>(null);
  const [parsedInvoice, setParsedInvoice] = useState<ParsedEInvoiceDto | null>(null);
  const [postingDate, setPostingDate] = useState(() => new Date().toISOString().slice(0, 10));
  const [dueDate, setDueDate] = useState('');
  const [paymentMode, setPaymentMode] = useState<ServicePaymentMode>('CREDIT');
  const [cashAccountCode, setCashAccountCode] = useState('1111');
  const [lines, setLines] = useState<ServicePurchaseLineDraft[]>([
    {
      key: 1,
      _rowKey: 'svc-line-1',
      description: '',
      debit_account_code: '642',
      amount: '0',
      vat_rate: '10',
    },
  ]);
  const [nextLineKey, setNextLineKey] = useState(2);
  const [invoiceSerial, setInvoiceSerial] = useState('');
  const [invoiceNo, setInvoiceNo] = useState('');
  const [invoiceDate, setInvoiceDate] = useState('');
  const [partnerTaxCode, setPartnerTaxCode] = useState('');
  const [idempotencyKey, setIdempotencyKey] = useState(
    () => `sp-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`,
  );
  const [postedResult, setPostedResult] = useState<ServicePurchaseResult | null>(null);

  const suppliersQuery = useQuery({
    queryKey: ['mdm', 'suppliers'],
    queryFn: mdmApi.listSuppliers,
    retry: false,
  });
  const accountsQuery = useQuery({
    queryKey: ['accounting', 'accounts'],
    queryFn: setupApi.listAccounts,
    retry: false,
  });

  const suppliers = suppliersQuery.data ?? [];
  const detailAccounts = useMemo(
    () => (accountsQuery.data ?? []).filter((a) => a.is_active && a.is_detail),
    [accountsQuery.data],
  );
  const defaultExpenseAccount = useMemo(() => {
    const preferred = ['642', '6422', '6421', '641', '242'];
    for (const code of preferred) {
      if (detailAccounts.some((a) => a.account_code === code)) return code;
    }
    return detailAccounts.find((a) => a.account_code.startsWith('64'))?.account_code ?? '642';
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
  const masterDataError = suppliersQuery.error ?? accountsQuery.error;

  const periodStatus = resolvePostingPeriodStatus(postingDate, periods);
  const preview = computeServicePurchasePreviewScaled(lines);

  const parseXmlMutation = useMutation({
    mutationFn: (xmlContent: string) => tradingApi.parseEInvoiceXml('INPUT', xmlContent),
    onSuccess: (parsed) => {
      setParsedInvoice(parsed);
      setPostingDate(parsed.invoice_date);
      setInvoiceSerial(parsed.invoice_serial);
      setInvoiceNo(parsed.invoice_no);
      setInvoiceDate(parsed.invoice_date);
      setPartnerTaxCode(parsed.seller.tax_code || '');
      if (parsed.lines.length > 0) {
        const mapped = mapParsedEInvoiceToServiceLines(parsed, defaultExpenseAccount);
        setLines(mapped);
        setNextLineKey(mapped.length + 1);
      }
      form.setFieldsValue({
        ...(parsed.matched_partner_id ? { supplier_id: parsed.matched_partner_id } : {}),
        description: `Mua dịch vụ HĐ ${parsed.invoice_serial}-${parsed.invoice_no} (${parsed.seller.name})`,
      });
      void message.success(`Đã đọc HĐĐT dịch vụ ${parsed.invoice_serial}-${parsed.invoice_no}`);
    },
    onError: (err: Error) => void message.error(err.message),
  });

  const createMutation = useMutation({
    mutationFn: (values: { supplier_id: number; description: string }) => {
      for (const l of lines) {
        if (!l.description.trim()) {
          return Promise.reject(new Error('Vui lòng nhập diễn giải dịch vụ cho tất cả các dòng'));
        }
        if (!l.debit_account_code.trim()) {
          return Promise.reject(new Error('Vui lòng chọn tài khoản chi phí / trả trước'));
        }
        const amt = parseDecimalScaled(l.amount);
        if (amt === null || amt <= 0n) {
          return Promise.reject(new Error('Số tiền dịch vụ mỗi dòng phải > 0'));
        }
      }

      return tradingApi.postServicePurchase({
        supplier_id: values.supplier_id,
        posting_date: postingDate,
        payment_mode: paymentMode,
        ...(paymentMode !== 'CREDIT' ? { cash_account_code: cashAccountCode } : {}),
        ...(paymentMode === 'CREDIT' && dueDate.trim() ? { due_date: dueDate.trim() } : {}),
        description: values.description,
        idempotency_key: idempotencyKey,
        lines: lines.map((l) => ({
          description: l.description.trim(),
          debit_account_code: l.debit_account_code.trim(),
          amount: l.amount.trim(),
          ...(l.vat_rate !== 'KCT' ? { vat_rate: l.vat_rate } : {}),
          ...(l.vat_override !== undefined && l.vat_override.trim() !== ''
            ? { vat_amount: l.vat_override.trim() }
            : {}),
        })),
        ...(invoiceSerial.trim() ? { invoice_serial: invoiceSerial.trim() } : {}),
        ...(invoiceNo.trim() ? { invoice_no: invoiceNo.trim() } : {}),
        ...(invoiceDate.trim() ? { invoice_date: invoiceDate.trim() } : {}),
        ...(partnerTaxCode.trim() ? { partner_tax_code: partnerTaxCode.trim() } : {}),
      });
    },
    onSuccess: async (res) => {
      setPostedResult(res);
      const nextKey = `sp-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`;
      setIdempotencyKey(nextKey);
      form.setFieldValue('idempotency_key', nextKey);
      await queryClient.invalidateQueries({ queryKey: ['treasury', 'ar-ap-summary'] });
      await queryClient.invalidateQueries({ queryKey: ['accounting', 'vouchers'] });
      await queryClient.invalidateQueries({ queryKey: ['trading', 'purchases'] });
      void message.success(`Đã ghi sổ chứng từ mua dịch vụ: ${res.voucher.voucher_number}`);
    },
    onError: (err: Error) => void message.error(err.message),
  });

  const tableRows = lines.map((l) => ({
    ...l,
    _rowKey: l._rowKey ?? `svc-line-${l.key}`,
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
            Lập Chứng từ Mua dịch vụ (642 / 242 / 154 &amp; Công nợ 331)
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
          <Typography.Text strong>Nạp từ XML HĐĐT Dịch vụ (NĐ 123 / TT78):</Typography.Text>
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
          message={`Không tải được danh mục NCC / Tài khoản: ${(masterDataError as Error).message}`}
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
          message={`Chưa tìm thấy Nhà cung cấp theo MST ${parsedInvoice.seller.tax_code || '(trống)'} (${parsedInvoice.seller.name}) — vui lòng chọn NCC thủ công hoặc tạo mới ở Danh mục Đối tác.`}
        />
      )}

      {postedResult && (
        <Alert
          type="success"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Đã ghi sổ ${postedResult.voucher.voucher_number} — Tổng thanh toán ${postedResult.grand_total} VND (Công nợ mở 331: ${postedResult.ap_open_amount} VND)`}
        />
      )}

      <Form
        form={form}
        layout="vertical"
        initialValues={{ description: 'Mua dịch vụ', idempotency_key: idempotencyKey }}
        onFinish={(vals) => createMutation.mutate(vals)}
      >
        <Row gutter={16}>
          <Col xs={24} md={10}>
            <Form.Item
              name="supplier_id"
              label="Nhà cung cấp dịch vụ"
              rules={[{ required: true, message: 'Chọn nhà cung cấp' }]}
            >
              <Select
                showSearch
                optionFilterProp="label"
                loading={suppliersQuery.isLoading}
                placeholder="Chọn nhà cung cấp..."
                options={suppliers.map((s) => ({
                  value: s.id,
                  label: `${s.code} - ${s.name}${s.tax_code ? ` (MST ${s.tax_code})` : ''}`,
                }))}
              />
            </Form.Item>
          </Col>
          <Col xs={24} md={6}>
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
          <Col xs={24} md={8}>
            <Form.Item label="Hình thức thanh toán">
              <Radio.Group
                value={paymentMode}
                onChange={(e) => {
                  const mode = e.target.value as ServicePaymentMode;
                  setPaymentMode(mode);
                  if (mode === 'CASH') setCashAccountCode('1111');
                  if (mode === 'BANK') setCashAccountCode('1121');
                }}
              >
                <Radio.Button value="CREDIT">Chưa thanh toán (331)</Radio.Button>
                <Radio.Button value="CASH">Tiền mặt (1111)</Radio.Button>
                <Radio.Button value="BANK">Ngân hàng (1121)</Radio.Button>
              </Radio.Group>
            </Form.Item>
          </Col>
        </Row>

        {paymentMode !== 'CREDIT' && (
          <Row gutter={16}>
            <Col xs={24} md={8}>
              <Form.Item label="Tài khoản tiền chi trả">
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
          </Row>
        )}

        <Tabs
          defaultActiveKey="accounting"
          items={[
            {
              key: 'accounting',
              label: '1. Hạch toán dịch vụ',
              children: (
                <>
                  <Table
                    size="small"
                    pagination={false}
                    rowKey="_rowKey"
                    dataSource={tableRows}
                    scroll={{ x: 960 }}
                    columns={[
                      {
                        title: '#',
                        width: 44,
                        render: (_v, _r, idx) => idx + 1,
                      },
                      {
                        title: 'Diễn giải dịch vụ',
                        width: 240,
                        render: (_v, rec) => (
                          <Input
                            placeholder="VD: Thuê văn phòng T12..."
                            value={rec.description}
                            onChange={(e) => {
                              const val = e.target.value;
                              setLines((prev) =>
                                prev.map((l) => (l.key === rec.key ? { ...l, description: val } : l)),
                              );
                            }}
                          />
                        ),
                      },
                      {
                        title: 'TK Chi phí / Trả trước',
                        width: 210,
                        render: (_v, rec) => (
                          <Select
                            style={{ width: '100%' }}
                            showSearch
                            optionFilterProp="label"
                            loading={accountsQuery.isLoading}
                            value={rec.debit_account_code}
                            onChange={(val) =>
                              setLines((prev) =>
                                prev.map((l) =>
                                  l.key === rec.key ? { ...l, debit_account_code: val } : l,
                                ),
                              )
                            }
                            options={detailAccounts.map((a) => ({
                              value: a.account_code,
                              label: `${a.account_code} - ${a.name_vi}`,
                            }))}
                          />
                        ),
                      },
                      {
                        title: 'Tiền chưa VAT',
                        width: 150,
                        render: (_v, rec) => (
                          <Input
                            value={rec.amount}
                            style={{ textAlign: 'right', fontVariantNumeric: 'tabular-nums' }}
                            onChange={(e) => {
                              const val = e.target.value;
                              setLines((prev) =>
                                prev.map((l) =>
                                  l.key === rec.key
                                    ? { ...l, amount: val, vat_override: undefined }
                                    : l,
                                ),
                              );
                            }}
                          />
                        ),
                      },
                      {
                        title: 'VAT (%)',
                        width: 105,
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
                        title: 'Tiền thuế GTGT',
                        width: 140,
                        align: 'right',
                        render: (_v, rec) =>
                          formatScaledDecimal(
                            computeServiceLineVatScaled(
                              rec.amount,
                              rec.vat_rate,
                              rec.vat_override,
                            ),
                          ),
                      },
                      {
                        title: '',
                        width: 48,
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
                          _rowKey: `svc-line-${k}`,
                          description: '',
                          debit_account_code: defaultExpenseAccount,
                          amount: '0',
                          vat_rate: '10',
                        },
                      ]);
                    }}
                  >
                    Thêm dòng dịch vụ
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
                        placeholder="VD: 0000123"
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
                    <Form.Item label="MST nhà cung cấp">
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
                    <Form.Item label="Hạn thanh toán (nếu ghi nợ 331)">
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
                    <Form.Item label="Idempotency Key">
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
              title="Tiền dịch vụ chưa thuế"
              value={formatScaledDecimal(preview.subtotalScaled)}
              suffix="VND"
              formatter={(v) => String(v)}
            />
          </Col>
          <Col xs={24} md={8}>
            <Statistic
              title="Thuế GTGT đầu vào (1331)"
              value={formatScaledDecimal(preview.vatScaled)}
              suffix="VND"
              formatter={(v) => String(v)}
            />
          </Col>
          <Col xs={24} md={8}>
            <Statistic
              title={
                paymentMode === 'CREDIT'
                  ? 'Tổng phải trả NCC (331)'
                  : `Tổng chi trả (${cashAccountCode})`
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
            Ghi sổ Mua dịch vụ
          </Button>
          <Button onClick={onCancel}>Hủy</Button>
        </Space>
      </Form>
    </Card>
  );
}
