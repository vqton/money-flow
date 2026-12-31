import { useState } from 'react';
import { Alert, Button, Card, Form, Input, InputNumber, Radio, Select, Space, Table, Tag, Typography, message } from 'antd';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import {
  mdmApi,
  treasuryApi,
  type AllocationInputDto,
  type OpenInvoiceDto,
  type PeriodDto,
  type TreasurySettlementResult,
} from '../../api/client';
import { formatScaledDecimal, parseDecimalScaled, resolvePostingPeriodStatus } from '../gl/VoucherFormPage';
import { computeFifoAllocations, type ArReceiptDraft } from '../reporting/arHelpers';
import { formatVnd } from '../reporting/format';

export interface CashBankFormPageProps {
  periods?: PeriodDto[];
  initialDraft?: ArReceiptDraft | null;
  onCancel: () => void;
  onSaved: () => void;
}

export function CashBankFormPage({ periods = [], initialDraft = null, onCancel }: CashBankFormPageProps) {
  const queryClient = useQueryClient();
  const [mode, setMode] = useState<'AR_RECEIPT' | 'AP_PAYMENT'>(initialDraft?.mode ?? 'AR_RECEIPT');
  const [postingDate, setPostingDate] = useState(() => new Date().toISOString().slice(0, 10));
  const [currencyCode, setCurrencyCode] = useState<'VND' | 'USD' | 'EUR' | 'JPY'>(
    initialDraft?.currencyCode ?? 'VND',
  );
  const [exchangeRate, setExchangeRate] = useState('1');
  const [amount, setAmount] = useState(initialDraft?.amount ?? '0');
  const [selectedPartnerId, setSelectedPartnerId] = useState<number | undefined>(
    initialDraft?.partnerId,
  );
  const [selectedBankAccountId, setSelectedBankAccountId] = useState<number | undefined>(undefined);
  const [allocMap, setAllocMap] = useState<Record<number, string>>(() =>
    initialDraft?.invoiceId && initialDraft.amount
      ? { [initialDraft.invoiceId]: initialDraft.amount }
      : {},
  );
  const [idempotencyKey, setIdempotencyKey] = useState(
    () => `tr-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`,
  );
  const [postedResult, setPostedResult] = useState<TreasurySettlementResult | null>(null);

  const customersQuery = useQuery({ queryKey: ['mdm', 'customers'], queryFn: mdmApi.listCustomers });
  const suppliersQuery = useQuery({ queryKey: ['mdm', 'suppliers'], queryFn: mdmApi.listSuppliers });
  const bankAccountsQuery = useQuery({ queryKey: ['mdm', 'bank-accounts'], queryFn: mdmApi.listBankAccounts });
  const summaryQuery = useQuery({ queryKey: ['treasury', 'ar-ap-summary'], queryFn: treasuryApi.arApSummary });
  const openInvoicesQuery = useQuery({
    queryKey: ['treasury', 'open-invoices', mode, selectedPartnerId],
    queryFn: () =>
      treasuryApi.listOpenInvoices(
        mode === 'AR_RECEIPT' ? 'CUSTOMER' : 'SUPPLIER',
        selectedPartnerId,
      ),
    enabled: selectedPartnerId !== undefined,
  });
  const customers = customersQuery.data ?? [];
  const suppliers = suppliersQuery.data ?? [];
  const bankAccounts = bankAccountsQuery.data ?? [];
  const rawOpenInvoices = openInvoicesQuery.data ?? [];
  const openInvoices = rawOpenInvoices.filter(
    (inv) => (inv.currency_code || 'VND').toUpperCase() === currencyCode,
  );
  const summary = summaryQuery.data;
  const masterDataError =
    customersQuery.error ??
    suppliersQuery.error ??
    bankAccountsQuery.error ??
    summaryQuery.error ??
    openInvoicesQuery.error;

  const periodStatus = resolvePostingPeriodStatus(postingDate, periods);
  const partnerBalance =
    mode === 'AR_RECEIPT'
      ? summary?.ar?.find((c) => c.id === selectedPartnerId)?.balance
      : summary?.ap?.find((s) => s.id === selectedPartnerId)?.balance;

  const createMutation = useMutation({
    mutationFn: (values: { cash_account_code: string; description: string }) => {
      if (!selectedPartnerId) {
        return Promise.reject(new Error('Vui lòng chọn đối tượng'));
      }
      const totalScaled = parseDecimalScaled(amount);
      if (totalScaled === null || totalScaled <= 0n) {
        return Promise.reject(new Error('Số tiền phải hợp lệ (> 0)'));
      }
      if (currencyCode !== 'VND') {
        const rateScaled = parseDecimalScaled(exchangeRate);
        if (rateScaled === null || rateScaled <= 0n) {
          return Promise.reject(new Error('Tỷ giá quy đổi phải hợp lệ (> 0)'));
        }
      }
      const allocations: AllocationInputDto[] = [];
      let allocSumScaled = 0n;
      for (const inv of openInvoices) {
        const raw = (allocMap[inv.voucher_id] ?? '').trim();
        if (!raw || raw === '0') continue;
        const valScaled = parseDecimalScaled(raw);
        const rawOpen =
          currencyCode === 'VND' ? inv.open_amount : (inv.open_foreign_amount ?? inv.open_amount);
        const openScaled = parseDecimalScaled(rawOpen);
        if (valScaled === null || valScaled <= 0n) {
          return Promise.reject(new Error(`Số tiền phân bổ cho ${inv.voucher_number} không hợp lệ`));
        }
        if (openScaled !== null && valScaled > openScaled) {
          return Promise.reject(
            new Error(`Số tiền phân bổ cho ${inv.voucher_number} vượt quá số còn nợ`),
          );
        }
        allocSumScaled += valScaled;
        allocations.push({ invoice_voucher_id: inv.voucher_id, amount: raw });
      }
      if (allocSumScaled > totalScaled) {
        return Promise.reject(new Error('Tổng tiền phân bổ vượt quá số tiền thu/chi'));
      }
      const allocPayload = allocations.length > 0 ? allocations : undefined;
      const bankField =
        selectedBankAccountId !== undefined
          ? { bank_account_id: selectedBankAccountId }
          : { cash_account_code: values.cash_account_code };

      const fxFields =
        currencyCode === 'VND'
          ? { currency_code: 'VND' }
          : { currency_code: currencyCode, exchange_rate: exchangeRate.trim() };

      if (mode === 'AR_RECEIPT') {
        return treasuryApi.recordArReceipt({
          customer_id: selectedPartnerId,
          posting_date: postingDate,
          amount: amount.trim(),
          ...fxFields,
          ...bankField,
          description: values.description,
          idempotency_key: idempotencyKey,
          allocations: allocPayload,
        });
      }
      return treasuryApi.recordApPayment({
        supplier_id: selectedPartnerId,
        posting_date: postingDate,
        amount: amount.trim(),
        ...fxFields,
        ...bankField,
        description: values.description,
        idempotency_key: idempotencyKey,
        allocations: allocPayload,
      });
    },
    onSuccess: async (res) => {
      setPostedResult(res);
      setAllocMap({});
      setIdempotencyKey(`tr-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`);
      await queryClient.invalidateQueries({ queryKey: ['treasury', 'ar-ap-summary'] });
      await queryClient.invalidateQueries({ queryKey: ['treasury', 'open-invoices'] });
      await queryClient.invalidateQueries({ queryKey: ['reporting', 'ar-ap', 'summary'] });
      await queryClient.invalidateQueries({ queryKey: ['treasury', 'ar-ap', 'aging'] });
      void message.success(`Đã ghi sổ chứng từ ${res.voucher.voucher_number}`);
    },
    onError: (err: Error) => void message.error(err.message),
  });

  const parsedAmount = parseDecimalScaled(amount);
  const isAmountValid = parsedAmount !== null && parsedAmount > 0n;
  const allocatedTotalScaled = openInvoices.reduce((acc, inv) => {
    const v = parseDecimalScaled((allocMap[inv.voucher_id] ?? '').trim() || '0');
    return v !== null && v > 0n ? acc + v : acc;
  }, 0n);

  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Thu Tiền Khách hàng (131) / Chi Trả Nhà cung cấp (331)</Typography.Title>}
      extra={<Button onClick={onCancel}>Quay lại</Button>}
      styles={{
        header: { flexWrap: 'wrap', gap: 8, paddingTop: 12, paddingBottom: 12 },
        title: { flex: '1 1 auto', overflow: 'visible', whiteSpace: 'normal' },
      }}
    >
      {masterDataError && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Không tải được danh mục/công nợ: ${(masterDataError as Error).message}`}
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
          message={`Đã ghi sổ chứng từ ${postedResult.voucher.voucher_number}`}
          description={
            <>
              Số tiền: {postedResult.amount} {postedResult.currency_code ?? 'VND'}
              {postedResult.realized_fx_gain_loss && postedResult.realized_fx_gain_loss !== '0'
                ? ` · Chênh lệch tỷ giá (515/635): ${formatVnd(postedResult.realized_fx_gain_loss)} đ`
                : ''}
            </>
          }
        />
      )}
      <Form
        layout="vertical"
        style={{ maxWidth: 560 }}
        initialValues={{ cash_account_code: '1111', description: 'Thanh toán công nợ', idempotency_key: idempotencyKey }}
        onFinish={(values) => {
          if (!isAmountValid) {
            void message.error('Số tiền phải là số thập phân dương hợp lệ');
            return;
          }
          createMutation.mutate(values);
        }}
      >
        <Form.Item label="Nghiệp vụ">
          <Radio.Group
            value={mode}
            onChange={(e) => {
              setMode(e.target.value);
              setSelectedPartnerId(undefined);
              setAllocMap({});
              setIdempotencyKey(`tr-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`);
            }}
          >
            <Radio.Button value="AR_RECEIPT">Thu tiền khách hàng (131)</Radio.Button>
            <Radio.Button value="AP_PAYMENT">Chi trả nhà cung cấp (331)</Radio.Button>
          </Radio.Group>
        </Form.Item>
        <Form.Item label={mode === 'AR_RECEIPT' ? 'Khách hàng' : 'Nhà cung cấp'} required>
          <Select
            showSearch
            optionFilterProp="label"
            value={selectedPartnerId}
            onChange={(v) => {
              setSelectedPartnerId(v);
              setAllocMap({});
            }}
            placeholder={mode === 'AR_RECEIPT' ? 'Chọn khách hàng...' : 'Chọn nhà cung cấp...'}
            options={(mode === 'AR_RECEIPT' ? customers : suppliers).map((p) => ({
              value: p.id,
              label: `${p.code} — ${p.name}`,
            }))}
          />
        </Form.Item>
        {selectedPartnerId !== undefined && (
          <Typography.Paragraph type="secondary">
            Công nợ hiện tại: <strong>{partnerBalance ?? '0'} đ</strong>
          </Typography.Paragraph>
        )}
        <Form.Item label="Tài khoản ngân hàng công ty (UC-10 — tự động định khoản 112*)">
          <Select
            allowClear
            placeholder="Không chọn (dùng TK Tiền mặt/NH bên dưới)..."
            value={selectedBankAccountId}
            onChange={setSelectedBankAccountId}
            options={bankAccounts.map((b) => ({
              value: b.id,
              label: `${b.bank_name} — ${b.account_number} (TK ${b.gl_account_code})`,
            }))}
          />
        </Form.Item>
        {selectedBankAccountId === undefined && (
          <Form.Item name="cash_account_code" label="Tài khoản Tiền / Ngân hàng" rules={[{ required: true }]}>
            <Select
              options={[
                { value: '1111', label: '1111 — Tiền Việt Nam (Tiền mặt)' },
                { value: '1112', label: '1112 — Ngoại tệ (Tiền mặt)' },
                { value: '1121', label: '1121 — Tiền gửi ngân hàng (VND)' },
                { value: '1122', label: '1122 — Tiền gửi ngân hàng (Ngoại tệ)' },
              ]}
            />
          </Form.Item>
        )}
        <Form.Item label="Loại tiền" required>
          <Select
            value={currencyCode}
            onChange={(v) => {
              setCurrencyCode(v);
              setAllocMap({});
              if (v === 'VND') setExchangeRate('1');
            }}
            options={[
              { value: 'VND', label: 'VND — Đồng Việt Nam' },
              { value: 'USD', label: 'USD — Đô la Mỹ' },
              { value: 'EUR', label: 'EUR — Euro' },
              { value: 'JPY', label: 'JPY — Yên Nhật' },
            ]}
          />
        </Form.Item>
        {currencyCode !== 'VND' && (
          <Form.Item label={`Tỷ giá quy đổi (${currencyCode} -> VND)`} required>
            <InputNumber
              stringMode
              value={exchangeRate}
              onChange={(v) => setExchangeRate(v ?? '')}
              style={{ width: '100%' }}
              placeholder="25450"
            />
          </Form.Item>
        )}
        {selectedPartnerId !== undefined && openInvoices.length > 0 && (
          <div style={{ marginBottom: 16 }}>
            <Space style={{ marginBottom: 8, width: '100%', justifyContent: 'space-between' }} wrap>
              <Typography.Text strong>
                Cấn trừ vào hóa đơn chưa thu (Đã cấn trừ: {formatScaledDecimal(allocatedTotalScaled)} {currencyCode})
              </Typography.Text>
              <Space size={8}>
                <Button
                  size="small"
                  onClick={() => setAllocMap(computeFifoAllocations(amount, openInvoices, currencyCode))}
                  disabled={!isAmountValid}
                >
                  Tự động cấn trừ FIFO
                </Button>
                <Button size="small" onClick={() => setAllocMap({})}>
                  Xóa cấn trừ
                </Button>
              </Space>
            </Space>
            <Table<OpenInvoiceDto>
              rowKey="voucher_id"
              size="small"
              pagination={false}
              dataSource={openInvoices}
              columns={[
                { title: 'Số HĐ', dataIndex: 'voucher_number', width: 140 },
                { title: 'Ngày', dataIndex: 'posting_date', width: 110 },
                {
                  title: `Còn nợ (${currencyCode})`,
                  dataIndex: 'open_amount',
                  align: 'right',
                  render: (v: string, r) =>
                    currencyCode === 'VND'
                      ? formatVnd(v)
                      : `${r.open_foreign_amount ?? v} ${currencyCode}`,
                },
                {
                  title: `Cấn trừ (${currencyCode})`,
                  key: 'alloc',
                  width: 150,
                  render: (_v, r) => (
                    <InputNumber
                      stringMode
                      size="small"
                      value={allocMap[r.voucher_id] ?? ''}
                      onChange={(val) =>
                        setAllocMap((prev) => ({ ...prev, [r.voucher_id]: val ?? '' }))
                      }
                      style={{ width: 130 }}
                    />
                  ),
                },
              ]}
            />
            {parsedAmount !== null && parsedAmount > allocatedTotalScaled && (
              <Tag color="blue" style={{ marginTop: 8 }}>
                Tiền ứng trước chưa cấn trừ: {formatScaledDecimal(parsedAmount - allocatedTotalScaled)}{' '}
                {currencyCode}
              </Tag>
            )}
          </div>
        )}
        <Form.Item label="Ngày chứng từ" required>
          <Input type="date" value={postingDate} onChange={(e) => setPostingDate(e.target.value)} />
        </Form.Item>
        <Form.Item label={`Số tiền thanh toán (${currencyCode})`} required>
          <InputNumber stringMode value={amount} onChange={(v) => setAmount(v ?? '')} style={{ width: '100%' }} />
        </Form.Item>
        <Form.Item name="description" label="Diễn giải" rules={[{ required: true }]}>
          <Input.TextArea rows={3} maxLength={500} showCount />
        </Form.Item>
        <Form.Item name="idempotency_key" label="Mã chống trùng (Idempotency Key)" rules={[{ required: true }]}>
          <Input readOnly />
        </Form.Item>
        <Space>
          <Button
            type="primary"
            htmlType="submit"
            loading={createMutation.isPending}
            disabled={createMutation.isPending || (periods.length > 0 && periodStatus.state === 'CLOSED')}
          >
            {mode === 'AR_RECEIPT' ? 'Ghi sổ thu tiền (131)' : 'Ghi sổ chi trả (331)'}
          </Button>
          <Button onClick={onCancel}>Hủy</Button>
        </Space>
      </Form>
    </Card>
  );
}
