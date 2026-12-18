import { useState } from 'react';
import { Alert, Button, Card, Form, Input, InputNumber, Space, Table, Typography, message } from 'antd';
import { DeleteOutlined, PlusOutlined } from '@ant-design/icons';
import { useMutation, useQueryClient } from '@tanstack/react-query';
import { glApi } from '../../api/client';

export interface VoucherLineInput {
  key: string;
  description: string;
  debitAccount: string;
  creditAccount: string;
  amount: number;
}

export function validateVoucherLines(lines: VoucherLineInput[]): {
  valid: boolean;
  totalAmount: number;
  error?: string;
} {
  if (lines.length === 0) {
    return { valid: false, totalAmount: 0, error: 'Chứng từ phải có ít nhất 1 dòng hạch toán.' };
  }
  const hasInvalidLine = lines.some(
    (l) => !l.debitAccount.trim() || !l.creditAccount.trim() || l.amount <= 0,
  );
  if (hasInvalidLine) {
    return { valid: false, totalAmount: 0, error: 'Mỗi dòng phải có TK Nợ, TK Có và Số tiền > 0.' };
  }
  const hasSameAccount = lines.some(
    (l) => l.debitAccount.trim() && l.debitAccount.trim() === l.creditAccount.trim(),
  );
  if (hasSameAccount) {
    return { valid: false, totalAmount: 0, error: 'TK Nợ và TK Có trên cùng một dòng không được trùng nhau.' };
  }
  const totalAmount = lines.reduce((sum, l) => sum + l.amount, 0);
  return { valid: true, totalAmount };
}

export interface VoucherFormPageProps {
  isPeriodClosed?: boolean;
  onCancel: () => void;
  onSaved: () => void;
}

export function VoucherFormPage({ isPeriodClosed, onCancel, onSaved }: VoucherFormPageProps) {
  const queryClient = useQueryClient();
  const [voucherNo, setVoucherNo] = useState('');
  const [date, setDate] = useState(() => new Date().toISOString().slice(0, 10));
  const [postingDate, setPostingDate] = useState(() => new Date().toISOString().slice(0, 10));
  const [description, setDescription] = useState('');
  const [lines, setLines] = useState<VoucherLineInput[]>([
    { key: '1', description: 'Chi phí quản lý', debitAccount: '6421', creditAccount: '1111', amount: 2_000_000 },
  ]);

  const saveMutation = useMutation({
    mutationFn: (post: boolean) =>
      glApi.createVoucher({
        voucher_no: voucherNo,
        voucher_date: date,
        posting_date: postingDate,
        description,
        post,
        lines: lines.map((l) => ({
          description: l.description,
          debit_account: l.debitAccount,
          credit_account: l.creditAccount,
          amount: String(l.amount),
        })),
      }),
    onSuccess: async (_, post) => {
      await queryClient.invalidateQueries({ queryKey: ['gl', 'vouchers'] });
      void message.success(post ? 'Đã ghi sổ chứng từ' : 'Đã lưu nháp chứng từ');
      onSaved();
    },
    onError: (err: Error) => {
      void message.error(err.message);
    },
  });

  const validation = validateVoucherLines(lines);

  const updateLine = (key: string, field: keyof VoucherLineInput, value: string | number) => {
    setLines((prev) => prev.map((l) => (l.key === key ? { ...l, [field]: value } : l)));
  };

  const addLine = () => {
    setLines((prev) => [
      ...prev,
      { key: crypto.randomUUID(), description: '', debitAccount: '', creditAccount: '', amount: 0 },
    ]);
  };

  const removeLine = (key: string) => {
    setLines((prev) => prev.filter((l) => l.key !== key));
  };

  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Lập Chứng từ Kế toán</Typography.Title>}
      extra={
        <Space>
          <Button onClick={onCancel}>Quay lại</Button>
          <Button
            disabled={!validation.valid}
            loading={saveMutation.isPending}
            onClick={() => saveMutation.mutate(false)}
          >
            Lưu nháp
          </Button>
          <Button
            type="primary"
            disabled={!validation.valid || isPeriodClosed}
            loading={saveMutation.isPending}
            onClick={() => saveMutation.mutate(true)}
          >
            Ghi sổ
          </Button>
        </Space>
      }
    >
      {isPeriodClosed && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 16 }}
          message="Kỳ kế toán đã khóa — không thể ghi sổ chứng từ mới."
        />
      )}

      <Form layout="inline" style={{ marginBottom: 16 }}>
        <Form.Item label="Số CT">
          <Input value={voucherNo} onChange={(e) => setVoucherNo(e.target.value)} style={{ width: 140 }} />
        </Form.Item>
        <Form.Item label="Ngày CT">
          <Input type="date" value={date} onChange={(e) => setDate(e.target.value)} />
        </Form.Item>
        <Form.Item label="Ngày HT">
          <Input type="date" value={postingDate} onChange={(e) => setPostingDate(e.target.value)} />
        </Form.Item>
        <Form.Item label="Diễn giải">
          <Input
            value={description}
            onChange={(e) => setDescription(e.target.value)}
            placeholder="Nội dung chứng từ..."
            style={{ width: 320 }}
          />
        </Form.Item>
      </Form>

      <Table
        rowKey="key"
        dataSource={lines}
        pagination={false}
        columns={[
          {
            title: 'Diễn giải dòng',
            dataIndex: 'description',
            render: (v: string, r) => (
              <Input value={v} onChange={(e) => updateLine(r.key, 'description', e.target.value)} />
            ),
          },
          {
            title: 'TK Nợ',
            dataIndex: 'debitAccount',
            width: 110,
            render: (v: string, r) => (
              <Input value={v} onChange={(e) => updateLine(r.key, 'debitAccount', e.target.value)} />
            ),
          },
          {
            title: 'TK Có',
            dataIndex: 'creditAccount',
            width: 110,
            render: (v: string, r) => (
              <Input value={v} onChange={(e) => updateLine(r.key, 'creditAccount', e.target.value)} />
            ),
          },
          {
            title: 'Số tiền (VND)',
            dataIndex: 'amount',
            width: 180,
            render: (v: number, r) => (
              <InputNumber
                min={0}
                value={v}
                style={{ width: '100%' }}
                onChange={(val) => updateLine(r.key, 'amount', val ?? 0)}
              />
            ),
          },
          {
            title: '',
            width: 60,
            render: (_, r) => (
              <Button type="text" danger icon={<DeleteOutlined />} onClick={() => removeLine(r.key)} />
            ),
          },
        ]}
      />

      <div style={{ marginTop: 12, display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
        <Button icon={<PlusOutlined />} onClick={addLine}>
          Thêm dòng
        </Button>
        <Typography.Text strong>
          Tổng Nợ = Tổng Có: {validation.totalAmount.toLocaleString('vi-VN')} đ
        </Typography.Text>
      </div>

      {!validation.valid && validation.error && (
        <Alert type="warning" showIcon style={{ marginTop: 12 }} message={validation.error} />
      )}
    </Card>
  );
}
