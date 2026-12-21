import { useState } from 'react';
import { Alert, Button, Card, Form, Input, InputNumber, Radio, Select, Space, Typography, message } from 'antd';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { mdmApi, treasuryApi, type PeriodDto, type TreasurySettlementResult } from '../../api/client';
import { parseDecimalScaled, resolvePostingPeriodStatus } from '../gl/VoucherFormPage';

export interface CashBankFormPageProps {
  periods?: PeriodDto[];
  onCancel: () => void;
  onSaved: () => void;
}

export function CashBankFormPage({ periods = [], onCancel }: CashBankFormPageProps) {
  const queryClient = useQueryClient();
  const [mode, setMode] = useState<'AR_RECEIPT' | 'AP_PAYMENT'>('AR_RECEIPT');
  const [postingDate, setPostingDate] = useState(() => new Date().toISOString().slice(0, 10));
  const [amount, setAmount] = useState('0');
  const [selectedPartnerId, setSelectedPartnerId] = useState<number | undefined>(undefined);
  const [idempotencyKey, setIdempotencyKey] = useState(
    () => `tr-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`,
  );
  const [postedResult, setPostedResult] = useState<TreasurySettlementResult | null>(null);

  const customersQuery = useQuery({ queryKey: ['mdm', 'customers'], queryFn: mdmApi.listCustomers });
  const suppliersQuery = useQuery({ queryKey: ['mdm', 'suppliers'], queryFn: mdmApi.listSuppliers });
  const summaryQuery = useQuery({ queryKey: ['treasury', 'ar-ap-summary'], queryFn: treasuryApi.arApSummary });
  const customers = customersQuery.data ?? [];
  const suppliers = suppliersQuery.data ?? [];
  const summary = summaryQuery.data;
  const masterDataError = customersQuery.error ?? suppliersQuery.error ?? summaryQuery.error;

  const periodStatus = resolvePostingPeriodStatus(postingDate, periods);
  const partnerBalance =
    mode === 'AR_RECEIPT'
      ? summary?.ar.find((c) => c.id === selectedPartnerId)?.balance
      : summary?.ap.find((s) => s.id === selectedPartnerId)?.balance;

  const createMutation = useMutation({
    mutationFn: (values: { cash_account_code: string; description: string }) => {
      if (!selectedPartnerId) {
        return Promise.reject(new Error('Vui lòng chọn đối tượng'));
      }
      if (mode === 'AR_RECEIPT') {
        return treasuryApi.recordArReceipt({
          customer_id: selectedPartnerId,
          posting_date: postingDate,
          amount: amount.trim(),
          cash_account_code: values.cash_account_code,
          description: values.description,
          idempotency_key: idempotencyKey,
        });
      }
      return treasuryApi.recordApPayment({
        supplier_id: selectedPartnerId,
        posting_date: postingDate,
        amount: amount.trim(),
        cash_account_code: values.cash_account_code,
        description: values.description,
        idempotency_key: idempotencyKey,
      });
    },
    onSuccess: async (res) => {
      setPostedResult(res);
      setIdempotencyKey(`tr-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`);
      await queryClient.invalidateQueries({ queryKey: ['treasury', 'ar-ap-summary'] });
      void message.success(`Đã ghi sổ chứng từ ${res.voucher.voucher_number}`);
    },
    onError: (err: Error) => void message.error(err.message),
  });

  const parsedAmount = parseDecimalScaled(amount);
  const isAmountValid = parsedAmount !== null && parsedAmount > 0n;

  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Thu Tiền Khách hàng (131) / Chi Trả Nhà cung cấp (331)</Typography.Title>}
      extra={<Button onClick={onCancel}>Quay lại</Button>}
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
          description={`Số tiền: ${postedResult.amount} đ`}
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
            onChange={setSelectedPartnerId}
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
        <Form.Item name="cash_account_code" label="Tài khoản Tiền / Ngân hàng" rules={[{ required: true }]}>
          <Select
            options={[
              { value: '1111', label: '1111 — Tiền Việt Nam (Tiền mặt)' },
              { value: '1121', label: '1121 — Tiền gửi ngân hàng (VND)' },
            ]}
          />
        </Form.Item>
        <Form.Item label="Ngày chứng từ" required>
          <Input type="date" value={postingDate} onChange={(e) => setPostingDate(e.target.value)} />
        </Form.Item>
        <Form.Item label="Số tiền thanh toán (VND)" required>
          <InputNumber stringMode value={amount} onChange={(v) => setAmount(v ?? '')} style={{ width: '100%' }} />
        </Form.Item>
        <Form.Item name="description" label="Diễn giải" rules={[{ required: true }]}>
          <Input />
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
