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
import { DeleteOutlined, FileTextOutlined, PlusOutlined, UploadOutlined } from '@ant-design/icons';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import {
  type ParsedEInvoiceDto,
  type PeriodDto,
  type PostVoucherRequest,
  glApi,
  setupApi,
  tradingApi,
} from '../../api/client';

const MAX_FRACTION_DIGITS = 4;
const MAX_INTEGER_DIGITS = 14;
const MAX_SCALED_AMOUNT = 99_999_999_999_999_9999n; // NUMERIC(18,4) max: 14 integer + 4 fraction digits

export interface VoucherLineInput {
  key: string;
  accountCode: string;
  debit: string;
  credit: string;
}

/**
 * Parses a non-negative decimal string strictly into scaled `BigInt` (scale = 4, `NUMERIC(18,4)`).
 * Rejects scientific notation, negative signs, >4 fractional digits, >14 integer digits, or empty strings.
 */
export function parseDecimalScaled(raw: string): bigint | null {
  const trimmed = raw.trim();
  if (!/^\d+(\.\d+)?$/.test(trimmed)) {
    return null;
  }
  const [intPartRaw, fracPart = ''] = trimmed.split('.');
  if (fracPart.length > MAX_FRACTION_DIGITS) {
    return null;
  }
  const intPart = intPartRaw.replace(/^0+(?=\d)/, '');
  if (intPart.length > MAX_INTEGER_DIGITS) {
    return null;
  }
  const paddedFrac = fracPart.padEnd(MAX_FRACTION_DIGITS, '0');
  const scaled = BigInt(`${intPart}${paddedFrac}`);
  return scaled <= MAX_SCALED_AMOUNT ? scaled : null;
}

/** Formats a scaled `BigInt` (scale = 4) into a readable Vietnamese decimal string without float conversion. */
export function formatScaledDecimal(scaled: bigint): string {
  const intVal = scaled / 10_000n;
  const fracVal = scaled % 10_000n;
  const intFormatted = intVal.toString().replace(/\B(?=(\d{3})+(?!\d))/g, '.');
  if (fracVal === 0n) {
    return intFormatted;
  }
  const fracTrimmed = fracVal.toString().padStart(4, '0').replace(/0+$/, '');
  return `${intFormatted},${fracTrimmed}`;
}

export function resolvePostingPeriodStatus(
  postingDate: string,
  periods: PeriodDto[],
): { state: 'OPEN' | 'CLOSED' | 'UNMATCHED' | 'INVALID_DATE'; periodCode?: string } {
  if (!/^\d{4}-\d{2}-\d{2}$/.test(postingDate)) {
    return { state: 'INVALID_DATE' };
  }
  const matched = periods.find(
    (p) => postingDate >= p.start_date && postingDate <= p.end_date,
  );
  if (!matched) {
    return { state: 'UNMATCHED' };
  }
  return {
    state: matched.is_closed ? 'CLOSED' : 'OPEN',
    periodCode: matched.period_code,
  };
}

export function validateVoucherLines(lines: VoucherLineInput[]): {
  valid: boolean;
  totalDebit: string;
  totalCredit: string;
  error?: string;
} {
  if (lines.length < 2) {
    return { valid: false, totalDebit: '0', totalCredit: '0', error: 'Chứng từ phải có ít nhất 2 dòng Nợ/Có.' };
  }
  let sumDebit = 0n;
  let sumCredit = 0n;
  for (const line of lines) {
    if (!line.accountCode.trim()) {
      return { valid: false, totalDebit: '0', totalCredit: '0', error: 'Mỗi dòng phải có Số TK.' };
    }
    const d = parseDecimalScaled(line.debit);
    const c = parseDecimalScaled(line.credit);
    if (d === null || c === null) {
      return {
        valid: false,
        totalDebit: '0',
        totalCredit: '0',
        error: 'Số tiền không hợp lệ (chỉ nhập số >= 0, tối đa 14 chữ số nguyên và 4 chữ số thập phân).',
      };
    }
    if ((d === 0n && c === 0n) || (d > 0n && c > 0n)) {
      return { valid: false, totalDebit: '0', totalCredit: '0', error: 'Mỗi dòng chỉ ghi Nợ hoặc Có (> 0).' };
    }
    sumDebit += d;
    sumCredit += c;
    if (sumDebit > MAX_SCALED_AMOUNT || sumCredit > MAX_SCALED_AMOUNT) {
      return {
        valid: false,
        totalDebit: formatScaledDecimal(sumDebit),
        totalCredit: formatScaledDecimal(sumCredit),
        error: 'Tổng số tiền vượt quá giới hạn NUMERIC(18,4).',
      };
    }
  }
  const totalDebit = formatScaledDecimal(sumDebit);
  const totalCredit = formatScaledDecimal(sumCredit);
  if (sumDebit <= 0n || sumDebit !== sumCredit) {
    return { valid: false, totalDebit, totalCredit, error: 'Tổng Nợ phải bằng Tổng Có và > 0.' };
  }
  return { valid: true, totalDebit, totalCredit };
}

/**
 * Generates balanced double-entry lines from a parsed Decree 123 / TT78 e-invoice XML preview
 * without float conversion (`parseDecimalScaled` + `BigInt`).
 */
export function buildLinesFromParsedEInvoice(
  parsed: ParsedEInvoiceDto,
  regimeCode?: string,
): VoucherLineInput[] {
  const net = String(parsed.total_net ?? '0').trim() || '0';
  const vat = String(parsed.total_vat ?? '0').trim() || '0';
  const gross = String(parsed.total_gross ?? '0').trim() || '0';
  const vatScaled = parseDecimalScaled(vat) ?? 0n;
  const expenseAcc = regimeCode === 'TT133_2016' ? '6422' : '642';

  if (parsed.mode === 'OUTPUT') {
    const out: VoucherLineInput[] = [
      { key: crypto.randomUUID(), accountCode: '131', debit: gross, credit: '0' },
      { key: crypto.randomUUID(), accountCode: '5111', debit: '0', credit: net },
    ];
    if (vatScaled > 0n) {
      out.push({ key: crypto.randomUUID(), accountCode: '3331', debit: '0', credit: vat });
    }
    return out;
  }

  const out: VoucherLineInput[] = [
    { key: crypto.randomUUID(), accountCode: expenseAcc, debit: net, credit: '0' },
  ];
  if (vatScaled > 0n) {
    out.push({ key: crypto.randomUUID(), accountCode: '1331', debit: vat, credit: '0' });
  }
  out.push({ key: crypto.randomUUID(), accountCode: '331', debit: '0', credit: gross });
  return out;
}

export interface VoucherFormPageProps {
  periods?: PeriodDto[];
  onCancel: () => void;
  onSaved: () => void;
}

type PostVoucherWithEinvoicePayload = PostVoucherRequest & {
  invoice_serial?: string | null;
  invoice_no?: string | null;
  invoice_date?: string | null;
  partner_tax_code?: string | null;
};

export function VoucherFormPage({ periods = [], onCancel, onSaved }: VoucherFormPageProps) {
  const queryClient = useQueryClient();
  const fileInputRef = useRef<HTMLInputElement | null>(null);
  const [idempotencyKey, setIdempotencyKey] = useState(() => crypto.randomUUID());
  const [postingDate, setPostingDate] = useState(() => new Date().toISOString().slice(0, 10));
  const [description, setDescription] = useState('');
  const [lines, setLines] = useState<VoucherLineInput[]>([
    { key: '1', accountCode: '642', debit: '2000000', credit: '0' },
    { key: '2', accountCode: '1111', debit: '0', credit: '2000000' },
  ]);

  // XML E-Invoice & Tab 2 VAT metadata
  const [xmlMode, setXmlMode] = useState<'INPUT' | 'OUTPUT'>('INPUT');
  const [parsedInvoice, setParsedInvoice] = useState<ParsedEInvoiceDto | null>(null);
  const [invoiceSerial, setInvoiceSerial] = useState('');
  const [invoiceNo, setInvoiceNo] = useState('');
  const [invoiceDate, setInvoiceDate] = useState('');
  const [partnerTaxCode, setPartnerTaxCode] = useState('');

  const accountsQuery = useQuery({
    queryKey: ['accounting', 'accounts'],
    queryFn: setupApi.listAccounts,
    retry: false,
  });

  const companyQuery = useQuery({
    queryKey: ['accounting', 'company'],
    queryFn: setupApi.getConfig,
    retry: false,
  });

  const leafAccounts = useMemo(
    () => (accountsQuery.data ?? []).filter((a) => a.is_active && a.is_detail),
    [accountsQuery.data],
  );

  const parseXmlMutation = useMutation({
    mutationFn: ({ mode, xml }: { mode: 'INPUT' | 'OUTPUT'; xml: string }) =>
      tradingApi.parseEInvoiceXml(mode, xml),
    onSuccess: (res) => {
      setParsedInvoice(res);
      setInvoiceSerial(res.invoice_serial);
      setInvoiceNo(res.invoice_no);
      setInvoiceDate(res.invoice_date);
      setPartnerTaxCode(res.mode === 'INPUT' ? res.seller.tax_code : res.buyer.tax_code);
      if (res.invoice_date) {
        setPostingDate(res.invoice_date);
      }
      const partyName = res.mode === 'INPUT' ? res.seller.name : res.buyer.name;
      setDescription(`Hóa đơn ${res.invoice_serial}-${res.invoice_no}${partyName ? ` (${partyName})` : ''}`);
      setLines(buildLinesFromParsedEInvoice(res, companyQuery.data?.regime_code));
      void message.success(`Đã nạp XML HĐĐT ${res.invoice_serial}-${res.invoice_no}`);
    },
    onError: (err: Error) => {
      void message.error(`Lỗi đọc XML HĐĐT: ${err.message}`);
    },
  });

  const saveMutation = useMutation({
    mutationFn: (_vars: { saveAndNew: boolean }) => {
      const payload: PostVoucherWithEinvoicePayload = {
        posting_date: postingDate,
        description,
        idempotency_key: idempotencyKey,
        lines: lines.map((l) => ({
          account_code: l.accountCode.trim(),
          debit: l.debit.trim(),
          credit: l.credit.trim(),
        })),
        ...(invoiceSerial.trim() ? { invoice_serial: invoiceSerial.trim() } : {}),
        ...(invoiceNo.trim() ? { invoice_no: invoiceNo.trim() } : {}),
        ...(invoiceDate.trim() ? { invoice_date: invoiceDate.trim() } : {}),
        ...(partnerTaxCode.trim() ? { partner_tax_code: partnerTaxCode.trim() } : {}),
      };
      return glApi.createVoucher(payload);
    },
    onSuccess: async (_data, vars) => {
      setIdempotencyKey(crypto.randomUUID());
      await queryClient.invalidateQueries({ queryKey: ['gl', 'vouchers'] });
      void message.success('Đã ghi sổ chứng từ');
      if (vars.saveAndNew) {
        setDescription('');
        setParsedInvoice(null);
        setInvoiceSerial('');
        setInvoiceNo('');
        setInvoiceDate('');
        setPartnerTaxCode('');
        setLines([
          { key: crypto.randomUUID(), accountCode: '', debit: '0', credit: '0' },
          { key: crypto.randomUUID(), accountCode: '', debit: '0', credit: '0' },
        ]);
      } else {
        onSaved();
      }
    },
    onError: (err: Error) => {
      void message.error(err.message);
    },
  });

  const validation = validateVoucherLines(lines);
  const periodStatus = resolvePostingPeriodStatus(postingDate, periods);
  const isPeriodBlocked = periodStatus.state === 'CLOSED';

  const updateLine = (key: string, field: keyof VoucherLineInput, value: string) => {
    setLines((prev) => prev.map((l) => (l.key === key ? { ...l, [field]: value } : l)));
  };

  const addLine = () => {
    setLines((prev) => [
      ...prev,
      { key: crypto.randomUUID(), accountCode: leafAccounts[0]?.account_code ?? '', debit: '0', credit: '0' },
    ]);
  };

  const removeLine = (key: string) => {
    setLines((prev) => prev.filter((l) => l.key !== key));
  };

  const handleXmlFileChange = async (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (!file) return;
    try {
      const text = await file.text();
      parseXmlMutation.mutate({ mode: xmlMode, xml: text });
    } catch (err) {
      void message.error(`Không đọc được file XML: ${err instanceof Error ? err.message : 'Lỗi đọc file'}`);
    } finally {
      e.target.value = '';
    }
  };

  const regimeBadge =
    companyQuery.data?.regime_code === 'TT133_2016'
      ? 'TT133/2016'
      : companyQuery.data?.regime_code === 'TT99_2025'
        ? 'TT99/2025'
        : null;

  return (
    <Card
      styles={{
        header: { flexWrap: 'wrap', gap: 8 },
        title: { flex: '1 1 auto', overflow: 'visible', whiteSpace: 'normal' },
      }}
      title={
        <Space wrap>
          <Typography.Title level={4} style={{ margin: 0 }}>
            Lập Chứng từ Kế toán / Phiếu kế toán
          </Typography.Title>
          {periodStatus.state === 'OPEN' && (
            <Tag color="green">Kỳ {periodStatus.periodCode}: Đang mở</Tag>
          )}
          {periodStatus.state === 'CLOSED' && (
            <Tag color="red">Kỳ {periodStatus.periodCode}: Đã khóa</Tag>
          )}
          {regimeBadge && <Tag color="geekblue">{regimeBadge}</Tag>}
        </Space>
      }
      extra={
        <Button onClick={onCancel}>Quay lại</Button>
      }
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
          <Typography.Text strong>Nạp từ XML HĐĐT (NĐ 123 / TT78):</Typography.Text>
          <Radio.Group
            size="small"
            value={xmlMode}
            onChange={(e) => setXmlMode(e.target.value as 'INPUT' | 'OUTPUT')}
          >
            <Radio.Button value="INPUT">Đầu vào (Mua)</Radio.Button>
            <Radio.Button value="OUTPUT">Đầu ra (Bán)</Radio.Button>
          </Radio.Group>
        </Space>
        <div>
          <input
            ref={fileInputRef}
            type="file"
            accept=".xml,text/xml,application/xml"
            style={{ display: 'none' }}
            onChange={(e) => void handleXmlFileChange(e)}
          />
          <Button
            icon={<UploadOutlined />}
            loading={parseXmlMutation.isPending}
            onClick={() => fileInputRef.current?.click()}
          >
            Chọn file .xml HĐĐT
          </Button>
        </div>
      </div>

      {parsedInvoice?.duplicate_voucher_id && (
        <Alert
          type="warning"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Cảnh báo trùng hóa đơn: ${parsedInvoice.invoice_serial}-${parsedInvoice.invoice_no} đã được hạch toán tại chứng từ ${parsedInvoice.duplicate_voucher_number ?? `#${parsedInvoice.duplicate_voucher_id}`}.`}
        />
      )}

      {(accountsQuery.isError || companyQuery.isError) && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Không tải được danh mục tài khoản hoặc cấu hình: ${((accountsQuery.error ?? companyQuery.error) as Error).message}`}
        />
      )}

      {periodStatus.state === 'CLOSED' && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Kỳ kế toán ${periodStatus.periodCode ?? ''} đã khóa — không thể ghi sổ chứng từ cho ngày ${postingDate}.`}
        />
      )}
      {periodStatus.state === 'UNMATCHED' && (
        <Alert
          type="warning"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Không có kỳ kế toán nào bao phủ ngày hạch toán ${postingDate}.`}
        />
      )}
      {periodStatus.state === 'INVALID_DATE' && (
        <Alert
          type="warning"
          showIcon
          style={{ marginBottom: 16 }}
          message="Ngày hạch toán không hợp lệ (định dạng YYYY-MM-DD)."
        />
      )}

      {/* MISA AMIS 70/30 Header */}
      <Row gutter={[16, 12]} style={{ marginBottom: 16 }}>
        <Col xs={24} md={16}>
          <Form layout="vertical">
            <Form.Item label="Diễn giải" required style={{ marginBottom: 8 }}>
              <Input
                value={description}
                onChange={(e) => setDescription(e.target.value)}
                placeholder="Nội dung chứng từ kế toán..."
              />
            </Form.Item>
            <Typography.Text type="secondary" style={{ fontSize: 12 }}>
              Mã định danh (Idempotency): {idempotencyKey}
            </Typography.Text>
          </Form>
        </Col>
        <Col xs={24} md={8}>
          <Form layout="vertical">
            <Form.Item label="Ngày hạch toán" required style={{ marginBottom: 8 }}>
              <Input type="date" value={postingDate} onChange={(e) => setPostingDate(e.target.value)} />
            </Form.Item>
            <Statistic
              title="Tổng tiền Nợ / Có"
              value={validation.totalDebit}
              suffix="đ"
              formatter={(v) => String(v)}
            />
          </Form>
        </Col>
      </Row>

      <Tabs
        defaultActiveKey="lines"
        items={[
          {
            key: 'lines',
            label: `1. Hạch toán Nợ / Có (${lines.length})`,
            children: (
              <>
                <Table
                  rowKey="key"
                  size="small"
                  dataSource={lines}
                  pagination={false}
                  scroll={{ x: 640 }}
                  columns={[
                    {
                      title: 'Tài khoản chi tiết',
                      dataIndex: 'accountCode',
                      width: 280,
                      render: (v: string, r) =>
                        leafAccounts.length > 0 ? (
                          <Select
                            showSearch
                            optionFilterProp="label"
                            style={{ width: '100%' }}
                            value={v || undefined}
                            placeholder="Chọn TK lá (is_detail)"
                            options={leafAccounts.map((a) => ({
                              label: `${a.account_code} — ${a.name_vi}`,
                              value: a.account_code,
                            }))}
                            onChange={(val) => updateLine(r.key, 'accountCode', val)}
                          />
                        ) : (
                          <Input
                            value={v}
                            placeholder="Số TK"
                            onChange={(e) => updateLine(r.key, 'accountCode', e.target.value)}
                          />
                        ),
                    },
                    {
                      title: 'Phát sinh Nợ (VND)',
                      dataIndex: 'debit',
                      width: 180,
                      render: (v: string, r) => (
                        <InputNumber<string>
                          stringMode
                          min="0"
                          value={v}
                          style={{ width: '100%' }}
                          onChange={(val) => updateLine(r.key, 'debit', val ?? '')}
                        />
                      ),
                    },
                    {
                      title: 'Phát sinh Có (VND)',
                      dataIndex: 'credit',
                      width: 180,
                      render: (v: string, r) => (
                        <InputNumber<string>
                          stringMode
                          min="0"
                          value={v}
                          style={{ width: '100%' }}
                          onChange={(val) => updateLine(r.key, 'credit', val ?? '')}
                        />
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
                          onClick={() => removeLine(r.key)}
                        />
                      ),
                    },
                  ]}
                />

                <div
                  style={{
                    marginTop: 12,
                    display: 'flex',
                    flexWrap: 'wrap',
                    justifyContent: 'space-between',
                    alignItems: 'center',
                    gap: 8,
                  }}
                >
                  <Button icon={<PlusOutlined />} onClick={addLine}>
                    Thêm dòng
                  </Button>
                  <Typography.Text strong>
                    Tổng Nợ: {validation.totalDebit} đ | Tổng Có: {validation.totalCredit} đ
                  </Typography.Text>
                </div>

                {!validation.valid && validation.error && (
                  <Alert type="warning" showIcon style={{ marginTop: 12 }} message={validation.error} />
                )}
              </>
            ),
          },
          {
            key: 'vat',
            label: `2. Hóa đơn GTGT${invoiceNo ? ` (${invoiceNo})` : ''}`,
            children: (
              <Row gutter={[16, 12]}>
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
                  <Form.Item label="Ngày hóa đơn">
                    <Input
                      type="date"
                      value={invoiceDate}
                      onChange={(e) => setInvoiceDate(e.target.value)}
                    />
                  </Form.Item>
                </Col>
                <Col xs={24} sm={6}>
                  <Form.Item label="MST đối tác">
                    <Input
                      value={partnerTaxCode}
                      placeholder="VD: 0301234567"
                      onChange={(e) => setPartnerTaxCode(e.target.value)}
                    />
                  </Form.Item>
                </Col>
              </Row>
            ),
          },
        ]}
      />

      <Divider style={{ margin: '16px 0' }} />

      <div style={{ display: 'flex', flexWrap: 'wrap', justifyContent: 'flex-end', gap: 8 }}>
        <Button onClick={onCancel}>Hủy</Button>
        <Button
          disabled={!validation.valid || isPeriodBlocked || periodStatus.state !== 'OPEN'}
          loading={saveMutation.isPending && saveMutation.variables?.saveAndNew === true}
          onClick={() => saveMutation.mutate({ saveAndNew: true })}
        >
          Ghi sổ &amp; Thêm mới
        </Button>
        <Button
          type="primary"
          disabled={!validation.valid || isPeriodBlocked || periodStatus.state !== 'OPEN'}
          loading={saveMutation.isPending && saveMutation.variables?.saveAndNew === false}
          onClick={() => saveMutation.mutate({ saveAndNew: false })}
        >
          Ghi sổ chứng từ
        </Button>
      </div>
    </Card>
  );
}
