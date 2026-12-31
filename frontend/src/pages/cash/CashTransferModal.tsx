import { useMemo, useState } from 'react';
import { Alert, Form, Input, Modal, Select, message } from 'antd';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { cashHubApi, setupApi } from '../../api/client';
import { getErrorMessage, isPositiveDecimal, makeIdempotencyKey } from '../reporting/format';

interface TransferForm {
  from_account: string;
  to_account: string;
  amount: string;
  posting_date: string;
  description: string;
}

export function CashTransferModalContent({ onSuccess }: { onSuccess: () => void }) {
  const queryClient = useQueryClient();
  const [form] = Form.useForm<TransferForm>();
  const [key, setKey] = useState(makeIdempotencyKey);

  const accountsQuery = useQuery({
    queryKey: ['accounting', 'accounts'],
    queryFn: setupApi.listAccounts,
    retry: false,
  });

  const cashBankAccounts = useMemo(
    () =>
      (Array.isArray(accountsQuery.data) ? accountsQuery.data : []).filter(
        (a) =>
          a.is_active &&
          a.is_detail &&
          (a.account_code.startsWith('111') || a.account_code.startsWith('112')),
      ),
    [accountsQuery.data],
  );

  const defaultFrom =
    cashBankAccounts.find((a) => a.account_code.startsWith('111'))?.account_code ?? '1111';
  const defaultTo =
    cashBankAccounts.find((a) => a.account_code.startsWith('112'))?.account_code ?? '1121';

  const mutation = useMutation({
    mutationFn: (v: TransferForm) =>
      cashHubApi.postTransfer({
        from_account: v.from_account.trim(),
        to_account: v.to_account.trim(),
        amount: v.amount.trim(),
        posting_date: v.posting_date,
        description: v.description.trim(),
        idempotency_key: key,
      }),
    onSuccess: async () => {
      setKey(makeIdempotencyKey());
      form.resetFields();
      void message.success('Đã ghi sổ chuyển tiền nội bộ');
      await queryClient.invalidateQueries({ queryKey: ['cash'] });
      onSuccess();
    },
    onError: (err) => void message.error(getErrorMessage(err)),
  });

  const options = cashBankAccounts.map((a) => ({
    value: a.account_code,
    label: `${a.account_code} — ${a.name_vi}`,
  }));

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
        id="cash-transfer-form"
        form={form}
        layout="vertical"
        initialValues={{
          from_account: defaultFrom,
          to_account: defaultTo,
          posting_date: new Date().toLocaleDateString('en-CA'),
          description: 'Nộp tiền mặt vào ngân hàng',
        }}
        onFinish={(v) => mutation.mutate(v)}
      >
        <Form.Item name="from_account" label="Chuyển từ TK (Có)" rules={[{ required: true }]}>
          <Select showSearch loading={accountsQuery.isLoading} options={options} />
        </Form.Item>
        <Form.Item name="to_account" label="Chuyển đến TK (Nợ)" rules={[{ required: true }]}>
          <Select showSearch loading={accountsQuery.isLoading} options={options} />
        </Form.Item>
        <Form.Item
          name="amount"
          label="Số tiền (VND)"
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
        <Form.Item name="posting_date" label="Ngày hạch toán" rules={[{ required: true }]}>
          <Input type="date" />
        </Form.Item>
        <Form.Item name="description" label="Diễn giải" rules={[{ required: true }]}>
          <Input.TextArea rows={3} maxLength={500} showCount />
        </Form.Item>
      </Form>
    </>
  );
}

export function CashTransferModal({ open, onClose }: { open: boolean; onClose: () => void }) {
  return (
    <Modal
      title="Chuyển tiền nội bộ (111 ↔ 112)"
      open={open}
      destroyOnHidden
      onCancel={onClose}
      okButtonProps={{ htmlType: 'submit', form: 'cash-transfer-form' }}
    >
      <CashTransferModalContent onSuccess={onClose} />
    </Modal>
  );
}
