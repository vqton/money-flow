import { useMemo, useRef, useState } from 'react';
import {
  Alert,
  Button,
  Card,
  Col,
  Divider,
  Form,
  Input,
  InputNumber,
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
import { DeleteOutlined, FileTextOutlined, PlusOutlined, UploadOutlined } from '@ant-design/icons';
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
  _rowKey?: string;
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

function computeLineAmountFormatted(qtyRaw: string, unitCostRaw: string): string {
  const q = parseDecimalScaled(qtyRaw);
  const u = parseDecimalScaled(unitCostRaw);
  if (q === null || u === null) return '0';
  return formatScaledDecimal((q * u) / 10_000n);
}

export function PurchaseFormPage({ periods = [], onCancel }: PurchaseFormPageProps) {
  const queryClient = useQueryClient();
  const [form] = Form.useForm();
  const fileInputRef = useRef<HTMLInputElement | null>(null);
  const [parsedInvoice, setParsedInvoice] = useState<ParsedEInvoiceDto | null>(null);
  const [postingDate, setPostingDate] = useState(() => new Date().toISOString().slice(0, 10));
  const [lines, setLines] = useState<PurchaseLineDraft[]>([
    { key: 1, _rowKey: 'pinv-line-1', qty: '1', unit_cost: '0' },
  ]);
  const [nextLineKey, setNextLineKey] = useState(2);
  const [freightCost, setFreightCost] = useState('0');
  const [vatRate, setVatRate] = useState('10');
  const [invoiceSerial, setInvoiceSerial] = useState('');
  const [invoiceNo, setInvoiceNo] = useState('');
  const [invoiceDate, setInvoiceDate] = useState('');
  const [partnerTaxCode, setPartnerTaxCode] = useState('');
  const [idempotencyKey, setIdempotencyKey] = useState(
    () => `pinv-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`,
  );
  const [postedResult, setPostedResult] = useState<PurchaseInvoiceResult | null>(null);

  const suppliersQuery = useQuery({ queryKey: ['mdm', 'suppliers'], queryFn: mdmApi.listSuppliers, retry: false });
  const warehousesQuery = useQuery({ queryKey: ['mdm', 'warehouses'], queryFn: mdmApi.listWarehouses, retry: false });
  const itemsQuery = useQuery({ queryKey: ['mdm', 'items'], queryFn: mdmApi.listItems, retry: false });
  const suppliers = suppliersQuery.data ?? [];
  const warehouses = warehousesQuery.data ?? [];
  const items = itemsQuery.data ?? [];
  const masterDataError = suppliersQuery.error ?? warehousesQuery.error ?? itemsQuery.error;

  const periodStatus = resolvePostingPeriodStatus(postingDate, periods);
  const previewTotal = computePurchaseLinesPreviewScaled(lines, freightCost, vatRate);

  const goodsSubtotal = useMemo(() => {
    let sum = 0n;
    for (const l of lines) {
      const q = parseDecimalScaled(l.qty);
      const u = parseDecimalScaled(l.unit_cost);
      if (q !== null && u !== null && q > 0n && u >= 0n) {
        sum += (q * u) / 10_000n;
      }
    }
    return sum;
  }, [lines]);

  const parseXmlMutation = useMutation({
    mutationFn: (xmlContent: string) => tradingApi.parseEInvoiceXml('INPUT', xmlContent),
    onSuccess: (parsed) => {
      setParsedInvoice(parsed);
      setPostingDate(parsed.invoice_date);
      setInvoiceSerial(parsed.invoice_serial);
      setInvoiceNo(parsed.invoice_no);
      setInvoiceDate(parsed.invoice_date);
      setPartnerTaxCode(parsed.seller.tax_code || '');
      const firstRate = parsed.lines[0]?.vat_rate;
      if (firstRate === '0.10') setVatRate('10');
      else if (firstRate === '0.08') setVatRate('8');
      else if (firstRate === '0.05') setVatRate('5');
      else if (firstRate === '0' || firstRate === 'KCT') setVatRate('0');
      if (parsed.lines.length > 0) {
        setLines(
          parsed.lines.map((l, idx) => ({
            key: idx + 1,
            _rowKey: `pinv-line-${idx + 1}`,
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
        ...(invoiceSerial.trim() ? { invoice_serial: invoiceSerial.trim() } : {}),
        ...(invoiceNo.trim() ? { invoice_no: invoiceNo.trim() } : {}),
        ...(invoiceDate.trim() ? { invoice_date: invoiceDate.trim() } : {}),
        ...(partnerTaxCode.trim() ? { partner_tax_code: partnerTaxCode.trim() } : {}),
      });
    },
    onSuccess: async (res) => {
      setPostedResult(res);
      const nextKey = `pinv-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`;
      setIdempotencyKey(nextKey);
      form.setFieldValue('idempotency_key', nextKey);
      await queryClient.invalidateQueries({ queryKey: ['trading', 'reconciliation'] });
      await queryClient.invalidateQueries({ queryKey: ['trading', 'purchases'] });
      await queryClient.invalidateQueries({ queryKey: ['treasury', 'ar-ap-summary'] });
      void message.success(`Đã ghi sổ hóa đơn mua hàng: ${res.voucher.voucher_number}`);
    },
    onError: (err: Error) => void message.error(err.message),
  });

  const tableRows = lines.map((l) => ({
    ...l,
    _rowKey: l._rowKey ?? `pinv-line-${l.key}`,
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
            Lập Hóa đơn Mua hàng (VAS 02 &amp; Công nợ 331)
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
          <Typography.Text strong>Nạp từ XML HĐĐT Đầu vào (NĐ 123 / TT78):</Typography.Text>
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
        </div>
      </div>

      {(parsedInvoice?.duplicate_voucher_id != null || parsedInvoice?.duplicate_voucher_number) && (
        <Alert
          type="warning"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Cảnh báo trùng hóa đơn: ${parsedInvoice.invoice_serial}-${parsedInvoice.invoice_no} đã tồn tại ở chứng từ ${parsedInvoice.duplicate_voucher_number ?? `#${parsedInvoice.duplicate_voucher_id}`}`}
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
      {periods.length > 0 && periodStatus.state === 'UNMATCHED' && (
        <Alert
          type="warning"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Không có kỳ kế toán nào bao phủ ngày ${postingDate} — không thể ghi sổ.`}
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
          description={`Tổng giá trị nhập kho: ${postedResult.total_inventory_value ?? '—'} đ | Tổng phải trả 331: ${postedResult.total_payable ?? '—'} đ`}
        />
      )}

      <Form
        form={form}
        layout="vertical"
        initialValues={{ description: 'Mua hàng nhập kho', idempotency_key: idempotencyKey }}
        onFinish={(values) => {
          if (previewTotal === null || previewTotal <= 0n) {
            void message.error('Số lượng và đơn giá phải hợp lệ (> 0)');
            return;
          }
          createMutation.mutate(values);
        }}
      >
        {/* MISA AMIS 70/30 Header */}
        <Row gutter={[16, 12]} style={{ marginBottom: 12 }}>
          <Col xs={24} md={16}>
            <Row gutter={[12, 0]}>
              <Col xs={24} sm={12}>
                <Form.Item
                  name="supplier_id"
                  label="Nhà cung cấp (TK 331)"
                  rules={[{ required: true, message: 'Chọn nhà cung cấp' }]}
                >
                  <Select
                    showSearch
                    optionFilterProp="label"
                    placeholder="Chọn nhà cung cấp..."
                    options={suppliers.map((s) => ({
                      value: s.id,
                      label: `${s.code} — ${s.name}`,
                    }))}
                  />
                </Form.Item>
              </Col>
              <Col xs={24} sm={12}>
                <Form.Item
                  name="warehouse_id"
                  label="Kho nhập"
                  rules={[{ required: true, message: 'Chọn kho' }]}
                >
                  <Select
                    showSearch
                    optionFilterProp="label"
                    placeholder="Chọn kho..."
                    options={warehouses.map((w) => ({
                      value: w.id,
                      label: `${w.code} — ${w.name}`,
                    }))}
                  />
                </Form.Item>
              </Col>
              <Col xs={24} sm={14}>
                <Form.Item name="description" label="Diễn giải" rules={[{ required: true }]}>
                  <Input />
                </Form.Item>
              </Col>
              <Col xs={24} sm={10}>
                <Form.Item
                  name="idempotency_key"
                  label="Mã chống trùng (Idempotency Key)"
                  rules={[{ required: true }]}
                >
                  <Input readOnly />
                </Form.Item>
              </Col>
            </Row>
          </Col>
          <Col xs={24} md={8}>
            <Form.Item label="Ngày chứng từ" required>
              <Input
                type="date"
                value={postingDate}
                onChange={(e) => setPostingDate(e.target.value)}
              />
            </Form.Item>
            <Statistic
              title="Tổng thanh toán (Ước tính)"
              value={previewTotal !== null ? formatScaledDecimal(previewTotal) : 'Không hợp lệ'}
              suffix={previewTotal !== null ? 'đ' : undefined}
              formatter={(v) => String(v)}
            />
          </Col>
        </Row>

        {/* 3-Tab Body */}
        <Tabs
          defaultActiveKey="items"
          items={[
            {
              key: 'items',
              label: `1. Hàng tiền (${lines.length})`,
              children: (
                <>
                  <Table
                    rowKey="_rowKey"
                    size="small"
                    pagination={false}
                    scroll={{ x: 760 }}
                    dataSource={tableRows}
                    columns={[
                      {
                        title: 'Vật tư / Hàng hóa',
                        dataIndex: 'item_id',
                        width: 280,
                        render: (val: number | undefined, r) => (
                          <Select
                            showSearch
                            optionFilterProp="label"
                            placeholder="Chọn hàng hóa..."
                            style={{ width: '100%' }}
                            value={val}
                            onChange={(next) =>
                              setLines((prev) =>
                                prev.map((row) =>
                                  row.key === r.key ? { ...row, item_id: next } : row,
                                ),
                              )
                            }
                            options={items.map((i) => ({
                              value: i.id,
                              label: `${i.sku} — ${i.name} (${i.uom})`,
                            }))}
                          />
                        ),
                      },
                      {
                        title: 'Số lượng',
                        dataIndex: 'qty',
                        width: 130,
                        render: (val: string, r) => (
                          <InputNumber
                            stringMode
                            value={val}
                            style={{ width: '100%' }}
                            onChange={(v) =>
                              setLines((prev) =>
                                prev.map((row) =>
                                  row.key === r.key ? { ...row, qty: v ?? '' } : row,
                                ),
                              )
                            }
                          />
                        ),
                      },
                      {
                        title: 'Đơn giá (VND)',
                        dataIndex: 'unit_cost',
                        width: 160,
                        render: (val: string, r) => (
                          <InputNumber
                            stringMode
                            value={val}
                            style={{ width: '100%' }}
                            onChange={(v) =>
                              setLines((prev) =>
                                prev.map((row) =>
                                  row.key === r.key ? { ...row, unit_cost: v ?? '' } : row,
                                ),
                              )
                            }
                          />
                        ),
                      },
                      {
                        title: 'Thành tiền',
                        key: 'lineAmount',
                        align: 'right',
                        width: 150,
                        render: (_, r) => (
                          <Typography.Text strong>
                            {computeLineAmountFormatted(r.qty, r.unit_cost)} đ
                          </Typography.Text>
                        ),
                      },
                      {
                        title: '',
                        width: 60,
                        render: (_, r) => (
                          <Button
                            type="text"
                            danger
                            icon={<DeleteOutlined />}
                            disabled={lines.length <= 1}
                            onClick={() =>
                              setLines((prev) => prev.filter((row) => row.key !== r.key))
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
                      setLines((prev) => [
                        ...prev,
                        { key: k, _rowKey: `pinv-line-${k}`, qty: '1', unit_cost: '0' },
                      ]);
                      setNextLineKey((n) => n + 1);
                    }}
                  >
                    Thêm dòng hàng hóa
                  </Button>
                </>
              ),
            },
            {
              key: 'vat',
              label: `2. Thuế GTGT (${vatRate}%${invoiceNo ? ` · ${invoiceNo}` : ''})`,
              children: (
                <Row gutter={[16, 12]}>
                  <Col xs={24} sm={6}>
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
                  </Col>
                  <Col xs={24} sm={6}>
                    <Form.Item label="Ký hiệu hóa đơn">
                      <Input
                        value={invoiceSerial}
                        placeholder="VD: 1C26TAA"
                        onChange={(e) => setInvoiceSerial(e.target.value)}
                      />
                    </Form.Item>
                  </Col>
                  <Col xs={24} sm={6}>
                    <Form.Item label="Số hóa đơn">
                      <Input
                        value={invoiceNo}
                        placeholder="VD: 0000123"
                        onChange={(e) => setInvoiceNo(e.target.value)}
                      />
                    </Form.Item>
                  </Col>
                  <Col xs={24} sm={6}>
                    <Form.Item label="MST NCC">
                      <Input
                        value={partnerTaxCode}
                        placeholder="VD: 0105556666"
                        onChange={(e) => setPartnerTaxCode(e.target.value)}
                      />
                    </Form.Item>
                  </Col>
                </Row>
              ),
            },
            {
              key: 'freight',
              label: `3. Chi phí mua hàng (${freightCost || '0'} đ)`,
              children: (
                <Row gutter={[16, 12]}>
                  <Col xs={24} sm={12}>
                    <Form.Item label="Chi phí vận chuyển / bốc xếp (phân bổ VAS 02)">
                      <InputNumber
                        stringMode
                        value={freightCost}
                        onChange={(v) => setFreightCost(v ?? '0')}
                        style={{ width: '100%' }}
                      />
                    </Form.Item>
                  </Col>
                </Row>
              ),
            },
          ]}
        />

        <Divider style={{ margin: '16px 0' }} />

        <div
          style={{
            display: 'flex',
            flexWrap: 'wrap',
            justifyContent: 'space-between',
            alignItems: 'center',
            gap: 12,
          }}
        >
          <Typography.Text strong>
            Tiền hàng: {formatScaledDecimal(goodsSubtotal)} đ | Tổng thanh toán:{' '}
            {previewTotal !== null ? `${formatScaledDecimal(previewTotal)} đ` : 'Không hợp lệ'}
          </Typography.Text>
          <Space>
            <Button onClick={onCancel}>Hủy</Button>
            <Button
              type="primary"
              htmlType="submit"
              loading={createMutation.isPending}
              disabled={
                createMutation.isPending || (periods.length > 0 && periodStatus.state !== 'OPEN')
              }
            >
              Ghi sổ hóa đơn mua
            </Button>
          </Space>
        </div>
      </Form>
    </Card>
  );
}
