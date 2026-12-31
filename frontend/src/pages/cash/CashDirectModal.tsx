import { useMemo, useState } from 'react';
import { Alert, Col, Form, Input, Modal, Row, Select, message } from 'antd';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { cashHubApi, setupApi, type DirectCashPayload } from '../../api/client';
import { getErrorMessage, isNonNegativeDecimal, isPositiveDecimal, makeIdempotencyKey } from '../reporting/format';

interface DirectForm {
  tx_type: DirectCashPayload['tx_type'];
  cash_account_code: string;
  counterpart_account: string;
  amount: string;
  vat_amount?: string;
  posting_date: string;
  description: string;
  invoice_serial?: string;
  invoice_no?: string;
  invoice_date?: string;
  partner_tax_code?: string;
}

function pickDefault(codes: string[], candidates: string[], fallback: string): string {
  for (const c of candidates) {
    if (codes.includes(c)) return c;
  }
  return codes[0] ?? fallback;
}

export function CashDirectModalContent({ onSuccess }: { onSuccess: () => void }) {
  const queryClient = useQueryClient();
  const [form] = Form.useForm<DirectForm>();
  const [key, setKey] = useState(makeIdempotencyKey);

  const accountsQuery = useQuery({
    queryKey: ['accounting', 'accounts'],
    queryFn: setupApi.listAccounts,
    retry: false,
  });

  const detailAccounts = useMemo(
    () =>
      (Array.isArray(accountsQuery.data) ? accountsQuery.data : []).filter(
        (a) => a.is_active && a.is_detail,
      ),
    [accountsQuery.data],
  );
  const cashBankAccounts = useMemo(
    () =>
      detailAccounts.filter(
        (a) => a.account_code.startsWith('111') || a.account_code.startsWith('112'),
      ),
    [detailAccounts],
  );
  const counterpartAccounts = useMemo(
    () =>
      detailAccounts.filter(
        (a) => !a.account_code.startsWith('111') && !a.account_code.startsWith('112'),
      ),
    [detailAccounts],
  );

  const defaultCash = pickDefault(
    cashBankAccounts.map((a) => a.account_code),
    ['1111', '111'],
    '1111',
  );
  const defaultCounterpart = pickDefault(
    counterpartAccounts.map((a) => a.account_code),
    ['642', '6422', '6421', '5111', '5113'],
    '642',
  );

  const mutation = useMutation({
    mutationFn: (v: DirectForm) =>
      cashHubApi.postDirect({
        tx_type: v.tx_type,
        cash_account_code: v.cash_account_code.trim(),
        counterpart_account: v.counterpart_account.trim(),
        amount: v.amount.trim(),
        vat_amount: (v.vat_amount ?? '').trim() || '0',
        posting_date: v.posting_date,
        description: v.description.trim(),
        invoice_serial: v.invoice_serial?.trim() || undefined,
        invoice_no: v.invoice_no?.trim() || undefined,
        invoice_date: v.invoice_date?.trim() || undefined,
        partner_tax_code: v.partner_tax_code?.trim() || undefined,
        idempotency_key: key,
      }),
    onSuccess: async () => {
      setKey(makeIdempotencyKey());
      form.resetFields();
      void message.success('Đã ghi sổ thu/chi trực tiếp');
      await queryClient.invalidateQueries({ queryKey: ['cash'] });
      onSuccess();
    },
    onError: (err) => void message.error(getErrorMessage(err)),
  });

  return (
    <>
      {accountsQuery.isError && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 12 }}
          message={`Không tải được hệ thống tài khoản: ${getErrorMessage(accountsQuery.error)}`}
        />
      )}
      <Form
        id="cash-direct-form"
        form={form}
        layout="vertical"
        initialValues={{
          tx_type: 'CASH_OUT',
          cash_account_code: defaultCash,
          counterpart_account: defaultCounterpart,
          vat_amount: '0',
          posting_date: new Date().toLocaleDateString('en-CA'),
        }}
        onFinish={(v) => mutation.mutate(v)}
      >
        <Form.Item name="tx_type" label="Loại" rules={[{ required: true }]}>
          <Select
            options={[
              { value: 'CASH_IN', label: 'Thu tiền mặt' },
              { value: 'CASH_OUT', label: 'Chi tiền mặt' },
              { value: 'BANK_IN', label: 'Thu qua ngân hàng' },
              { value: 'BANK_OUT', label: 'Chi qua ngân hàng' },
            ]}
          />
        </Form.Item>
        <Row gutter={12}>
          <Col span={12}>
            <Form.Item name="cash_account_code" label="TK Tiền (111*/112*)" rules={[{ required: true }]}>
              <Select
                showSearch
                loading={accountsQuery.isLoading}
                options={cashBankAccounts.map((a) => ({
                  value: a.account_code,
                  label: `${a.account_code} — ${a.name_vi}`,
                }))}
              />
            </Form.Item>
          </Col>
          <Col span={12}>
            <Form.Item name="counterpart_account" label="TK đối ứng" rules={[{ required: true }]}>
              <Select
                showSearch
                loading={accountsQuery.isLoading}
                options={counterpartAccounts.map((a) => ({
                  value: a.account_code,
                  label: `${a.account_code} — ${a.name_vi}`,
                }))}
              />
            </Form.Item>
          </Col>
        </Row>
        <Row gutter={12}>
          <Col span={12}>
            <Form.Item
              name="amount"
              label="Số tiền chưa VAT (VND)"
              rules={[
                { required: true },
                {
                  validator: (_, v: string) =>
                    !v || isPositiveDecimal(v)
                      ? Promise.resolve()
                      : Promise.reject(new Error('Số tiền phải > 0')),
                },
              ]}
            >
              <Input />
            </Form.Item>
          </Col>
          <Col span={12}>
            <Form.Item
              name="vat_amount"
              label="Tiền VAT (VND)"
              rules={[
                {
                  validator: (_, v: string) =>
                    !v || isNonNegativeDecimal(v)
                      ? Promise.resolve()
                      : Promise.reject(new Error('VAT phải >= 0')),
                },
              ]}
            >
              <Input />
            </Form.Item>
          </Col>
        </Row>
        <Row gutter={12}>
          <Col span={12}>
            <Form.Item name="posting_date" label="Ngày hạch toán" rules={[{ required: true }]}>
              <Input type="date" />
            </Form.Item>
          </Col>
          <Col span={12}>
            <Form.Item name="partner_tax_code" label="MST đối tác (HĐĐT)">
              <Input placeholder="Tuỳ chọn" />
            </Form.Item>
          </Col>
        </Row>
        <Row gutter={12}>
          <Col span={8}>
            <Form.Item name="invoice_serial" label="Ký hiệu HĐ">
              <Input placeholder="1C26TYY" />
            </Form.Item>
          </Col>
          <Col span={8}>
            <Form.Item name="invoice_no" label="Số hóa đơn">
              <Input placeholder="00001234" />
            </Form.Item>
          </Col>
          <Col span={8}>
            <Form.Item name="invoice_date" label="Ngày HĐ">
              <Input type="date" />
            </Form.Item>
          </Col>
        </Row>
        <Form.Item name="description" label="Diễn giải" rules={[{ required: true }]}>
          <Input.TextArea rows={3} maxLength={500} showCount />
        </Form.Item>
      </Form>
    </>
  );
}

export function CashDirectModal({ open, onClose }: { open: boolean; onClose: () => void }) {
  return (
    <Modal
      title="Thu / Chi trực tiếp (không qua công nợ)"
      open={open}
      destroyOnHidden
      onCancel={onClose}
      okButtonProps={{ htmlType: 'submit', form: 'cash-direct-form' }}
    >
      <CashDirectModalContent onSuccess={onClose} />
    </Modal>
  );
}
