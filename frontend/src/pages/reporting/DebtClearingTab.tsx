import { useState } from 'react';
import {
  Alert,
  Button,
  Col,
  Input,
  InputNumber,
  Radio,
  Row,
  Select,
  Space,
  Table,
  Typography,
  message,
} from 'antd';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import {
  mdmApi,
  treasuryApi,
  type ClearDebtItemDto,
  type OpenInvoiceDto,
  type PeriodDto,
  type UnappliedCreditDto,
} from '../../api/client';
import {
  formatScaledDecimal,
  parseDecimalScaled,
  resolvePostingPeriodStatus,
} from '../gl/VoucherFormPage';
import { computeClearingPairsFifo } from './arHelpers';
import { formatVnd, getErrorMessage } from './format';

export interface DebtClearingTabProps {
  periods?: PeriodDto[];
}

export function DebtClearingTab({ periods = [] }: DebtClearingTabProps) {
  const queryClient = useQueryClient();
  const [partnerType, setPartnerType] = useState<'CUSTOMER' | 'SUPPLIER'>('SUPPLIER');
  const [partnerId, setPartnerId] = useState<number | undefined>(undefined);
  const [currencyCode, setCurrencyCode] = useState<'VND' | 'USD' | 'EUR' | 'JPY'>('VND');
  const [clearingDate, setClearingDate] = useState(() => new Date().toISOString().slice(0, 10));
  const [pairs, setPairs] = useState<ClearDebtItemDto[]>([]);
  const [manualCreditId, setManualCreditId] = useState<number | undefined>(undefined);
  const [manualInvoiceId, setManualInvoiceId] = useState<number | undefined>(undefined);
  const [idempotencyKey, setIdempotencyKey] = useState(
    () => `clr-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`,
  );

  const customersQuery = useQuery({ queryKey: ['mdm', 'customers'], queryFn: mdmApi.listCustomers });
  const suppliersQuery = useQuery({ queryKey: ['mdm', 'suppliers'], queryFn: mdmApi.listSuppliers });

  const creditsQuery = useQuery({
    queryKey: ['treasury', 'unapplied-credits', partnerType, partnerId],
    queryFn: () => treasuryApi.listUnappliedCredits(partnerType, partnerId),
    enabled: partnerId !== undefined,
  });

  const invoicesQuery = useQuery({
    queryKey: ['treasury', 'open-invoices', partnerType, partnerId],
    queryFn: () => treasuryApi.listOpenInvoices(partnerType, partnerId),
    enabled: partnerId !== undefined,
  });

  const partners =
    partnerType === 'CUSTOMER'
      ? (Array.isArray(customersQuery.data) ? customersQuery.data : [])
      : (Array.isArray(suppliersQuery.data) ? suppliersQuery.data : []);

  const rawCredits = Array.isArray(creditsQuery.data) ? creditsQuery.data : [];
  const rawInvoices = Array.isArray(invoicesQuery.data) ? invoicesQuery.data : [];

  const credits = rawCredits.filter((c) => (c.currency_code || 'VND').toUpperCase() === currencyCode);
  const invoices = rawInvoices.filter((i) => (i.currency_code || 'VND').toUpperCase() === currencyCode);

  const periodStatus = resolvePostingPeriodStatus(clearingDate, periods);

  const clearMutation = useMutation({
    mutationFn: () => {
      if (partnerId === undefined) {
        return Promise.reject(new Error('Vui lòng chọn đối tượng'));
      }
      if (pairs.length === 0) {
        return Promise.reject(new Error('Chưa có cặp chứng từ cấn trừ nào'));
      }
      for (const p of pairs) {
        const s = parseDecimalScaled(p.amount);
        if (s === null || s <= 0n) {
          return Promise.reject(new Error('Số tiền cấn trừ phải > 0'));
        }
      }
      return treasuryApi.clearDebt({
        partner_type: partnerType,
        partner_id: partnerId,
        clearing_date: clearingDate,
        currency_code: currencyCode,
        idempotency_key: idempotencyKey,
        items: pairs.map((p) => ({
          ...p,
          ...(currencyCode !== 'VND' ? { foreign_amount: p.amount } : {}),
        })),
      });
    },
    onSuccess: async (res) => {
      setPairs([]);
      setIdempotencyKey(`clr-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`);
      await queryClient.invalidateQueries({ queryKey: ['treasury', 'unapplied-credits'] });
      await queryClient.invalidateQueries({ queryKey: ['treasury', 'open-invoices'] });
      await queryClient.invalidateQueries({ queryKey: ['treasury', 'ar-ap-summary'] });
      await queryClient.invalidateQueries({ queryKey: ['treasury', 'ar-ap', 'aging'] });
      await queryClient.invalidateQueries({ queryKey: ['reporting', 'ar-ap', 'summary'] });
      const fxNote =
        res.fx_gain_515 !== '0' || res.fx_loss_635 !== '0'
          ? ` (515: ${formatVnd(res.fx_gain_515)} đ, 635: ${formatVnd(res.fx_loss_635)} đ)`
          : '';
      void message.success(
        `Đã cấn trừ ${res.cleared_count} cặp chứng từ (${formatVnd(res.total_cleared_vnd)} đ)${fxNote}`,
      );
    },
    onError: (err: Error) => void message.error(err.message),
  });

  const totalClearedScaled = pairs.reduce((acc, p) => {
    const s = parseDecimalScaled(p.amount);
    return s !== null && s > 0n ? acc + s : acc;
  }, 0n);

  const queryError =
    customersQuery.error ?? suppliersQuery.error ?? creditsQuery.error ?? invoicesQuery.error;

  const creditById = new Map(credits.map((c) => [c.voucher_id, c]));
  const invoiceById = new Map(invoices.map((i) => [i.voucher_id, i]));

  const addManualPair = () => {
    if (manualCreditId === undefined || manualInvoiceId === undefined) return;
    if (
      pairs.some(
        (p) =>
          p.settlement_voucher_id === manualCreditId && p.invoice_voucher_id === manualInvoiceId,
      )
    ) {
      void message.warning('Cặp chứng từ này đã có trong danh sách cấn trừ');
      return;
    }
    const c = creditById.get(manualCreditId);
    const inv = invoiceById.get(manualInvoiceId);
    if (!c || !inv) return;
    const cAmt = parseDecimalScaled(
      currencyCode === 'VND' ? c.unapplied_amount : (c.unapplied_foreign_amount ?? c.unapplied_amount),
    ) ?? 0n;
    const iAmt = parseDecimalScaled(
      currencyCode === 'VND' ? inv.open_amount : (inv.open_foreign_amount ?? inv.open_amount),
    ) ?? 0n;
    const minAmt = cAmt < iAmt ? cAmt : iAmt;
    if (minAmt <= 0n) return;
    const intPart = (minAmt / 10_000n).toString();
    const frac = (minAmt % 10_000n).toString().padStart(4, '0').replace(/0+$/, '');
    const defaultAmt = frac ? `${intPart}.${frac}` : intPart;
    setPairs((prev) => [
      ...prev,
      { settlement_voucher_id: manualCreditId, invoice_voucher_id: manualInvoiceId, amount: defaultAmt },
    ]);
  };

  return (
    <Space direction="vertical" size={16} style={{ width: '100%' }}>
      {queryError && (
        <Alert
          type="error"
          showIcon
          message={`Không tải được dữ liệu cấn trừ: ${getErrorMessage(queryError)}`}
        />
      )}
      {periods.length > 0 && periodStatus.state === 'CLOSED' && (
        <Alert
          type="warning"
          showIcon
          message={`Kỳ kế toán ${periodStatus.periodCode} đã khóa — nếu cấn trừ ngoại tệ có chênh lệch tỷ giá (515/635), máy chủ sẽ từ chối.`}
        />
      )}
      {clearMutation.isError && (
        <Alert type="error" showIcon message={(clearMutation.error as Error).message} />
      )}

      <Space wrap>
        <Radio.Group
          value={partnerType}
          onChange={(e) => {
            setPartnerType(e.target.value);
            setPartnerId(undefined);
            setManualCreditId(undefined);
            setManualInvoiceId(undefined);
            setPairs([]);
          }}
        >
          <Radio.Button value="SUPPLIER">Phải trả NCC (331)</Radio.Button>
          <Radio.Button value="CUSTOMER">Phải thu KH (131)</Radio.Button>
        </Radio.Group>

        <Select
          showSearch
          optionFilterProp="label"
          style={{ width: 280 }}
          value={partnerId}
          onChange={(v) => {
            setPartnerId(v);
            setManualCreditId(undefined);
            setManualInvoiceId(undefined);
            setPairs([]);
          }}
          placeholder={partnerType === 'SUPPLIER' ? 'Chọn nhà cung cấp...' : 'Chọn khách hàng...'}
          options={partners.map((p) => ({
            value: p.id,
            label: `${p.code} — ${p.name}`,
          }))}
        />

        <Select
          value={currencyCode}
          style={{ width: 100 }}
          onChange={(v) => {
            setCurrencyCode(v);
            setPairs([]);
          }}
          options={[
            { value: 'VND', label: 'VND' },
            { value: 'USD', label: 'USD' },
            { value: 'EUR', label: 'EUR' },
            { value: 'JPY', label: 'JPY' },
          ]}
        />

        <Input
          type="date"
          aria-label="Ngày cấn trừ"
          value={clearingDate}
          onChange={(e) => setClearingDate(e.target.value)}
          style={{ width: 150 }}
        />

        <Button
          onClick={() => setPairs(computeClearingPairsFifo(credits, invoices, currencyCode))}
          disabled={credits.length === 0 || invoices.length === 0}
        >
          Tự động cấn trừ FIFO
        </Button>
        <Button onClick={() => setPairs([])} disabled={pairs.length === 0}>
          Xóa cấn trừ
        </Button>
        <Button
          type="primary"
          loading={clearMutation.isPending}
          disabled={pairs.length === 0 || clearMutation.isPending}
          onClick={() => clearMutation.mutate()}
        >
          Xác nhận cấn trừ ({formatScaledDecimal(totalClearedScaled)} {currencyCode})
        </Button>
      </Space>

      {partnerId === undefined ? (
        <Alert
          type="info"
          showIcon
          message="Chọn Khách hàng (131) hoặc Nhà cung cấp (331) để xem chứng từ ứng trước / trả lại và hóa đơn chưa thanh toán."
        />
      ) : (
        <>
          <Row gutter={[16, 16]}>
            <Col xs={24} lg={12}>
              <Typography.Title level={5}>
                Chứng từ ứng trước / giảm nợ chưa cấn trừ ({credits.length})
              </Typography.Title>
              <Table<UnappliedCreditDto & { _rowKey: string }>
                rowKey="_rowKey"
                size="small"
                loading={creditsQuery.isLoading}
                pagination={false}
                dataSource={credits.map((c) => ({ ...c, _rowKey: `clr-cr-${c.voucher_id}` }))}
                locale={{ emptyText: 'Không có chứng từ ứng trước / giảm nợ chưa cấn trừ.' }}
                columns={[
                  { title: 'Số CT', dataIndex: 'voucher_number', width: 120 },
                  { title: 'Ngày CT', dataIndex: 'posting_date', width: 110 },
                  {
                    title: `Chưa cấn trừ (${currencyCode})`,
                    dataIndex: 'unapplied_amount',
                    align: 'right',
                    render: (v: string, r) =>
                      currencyCode === 'VND' ? formatVnd(v) : (r.unapplied_foreign_amount ?? v),
                  },
                ]}
              />
            </Col>

            <Col xs={24} lg={12}>
              <Typography.Title level={5}>
                Hóa đơn chưa thanh toán ({invoices.length})
              </Typography.Title>
              <Table<OpenInvoiceDto & { _rowKey: string }>
                rowKey="_rowKey"
                size="small"
                loading={invoicesQuery.isLoading}
                pagination={false}
                dataSource={invoices.map((i) => ({ ...i, _rowKey: `clr-inv-${i.voucher_id}` }))}
                locale={{ emptyText: 'Không có hóa đơn chưa thanh toán.' }}
                columns={[
                  { title: 'Số HĐ', dataIndex: 'voucher_number', width: 120 },
                  { title: 'Ngày CT', dataIndex: 'posting_date', width: 110 },
                  {
                    title: `Còn nợ (${currencyCode})`,
                    dataIndex: 'open_amount',
                    align: 'right',
                    render: (v: string, r) =>
                      currencyCode === 'VND' ? formatVnd(v) : (r.open_foreign_amount ?? v),
                  },
                ]}
              />
            </Col>
          </Row>

          {credits.length > 0 && invoices.length > 0 && (
            <Space wrap>
              <Typography.Text strong>Ghép cặp thủ công:</Typography.Text>
              <Select
                style={{ width: 200 }}
                placeholder="Chọn chứng từ ứng trước..."
                value={manualCreditId}
                onChange={setManualCreditId}
                options={credits.map((c) => ({
                  value: c.voucher_id,
                  label: `${c.voucher_number} (${c.posting_date})`,
                }))}
              />
              <Select
                style={{ width: 200 }}
                placeholder="Chọn hóa đơn chưa trả..."
                value={manualInvoiceId}
                onChange={setManualInvoiceId}
                options={invoices.map((i) => ({
                  value: i.voucher_id,
                  label: `${i.voucher_number} (${i.posting_date})`,
                }))}
              />
              <Button
                onClick={addManualPair}
                disabled={manualCreditId === undefined || manualInvoiceId === undefined}
              >
                Thêm cặp
              </Button>
            </Space>
          )}
        </>
      )}

      {pairs.length > 0 && (
        <Table<ClearDebtItemDto & { _rowKey: string }>
          rowKey="_rowKey"
          size="small"
          pagination={false}
          dataSource={pairs.map((p) => ({
            ...p,
            _rowKey: `pair-${p.settlement_voucher_id}-${p.invoice_voucher_id}`,
          }))}
          columns={[
            {
              title: 'Chứng từ ứng trước',
              render: (_, r) =>
                creditById.get(r.settlement_voucher_id)?.voucher_number ??
                `#${r.settlement_voucher_id}`,
            },
            {
              title: 'Hóa đơn cấn trừ',
              render: (_, r) =>
                invoiceById.get(r.invoice_voucher_id)?.voucher_number ?? `#${r.invoice_voucher_id}`,
            },
            {
              title: `Số tiền cấn trừ (${currencyCode})`,
              width: 180,
              render: (_, r) => (
                <InputNumber
                  stringMode
                  size="small"
                  value={r.amount}
                  onChange={(val) =>
                    setPairs((prev) =>
                      prev.map((item) =>
                        item.settlement_voucher_id === r.settlement_voucher_id &&
                        item.invoice_voucher_id === r.invoice_voucher_id
                          ? { ...item, amount: val ?? '0' }
                          : item,
                      ),
                    )
                  }
                  style={{ width: 150 }}
                />
              ),
            },
            {
              title: '',
              width: 80,
              render: (_, r) => (
                <Button
                  size="small"
                  danger
                  onClick={() =>
                    setPairs((prev) =>
                      prev.filter(
                        (item) =>
                          !(
                            item.settlement_voucher_id === r.settlement_voucher_id &&
                            item.invoice_voucher_id === r.invoice_voucher_id
                          ),
                      ),
                    )
                  }
                >
                  Xóa
                </Button>
              ),
            },
          ]}
        />
      )}
    </Space>
  );
}
