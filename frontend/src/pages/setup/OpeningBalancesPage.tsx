import { useState } from 'react';
import { Alert, Button, Card, InputNumber, Table, Typography, message } from 'antd';
import { useMutation } from '@tanstack/react-query';
import { setupApi } from '../../api/client';

interface OpeningRow {
  code: string;
  name: string;
  debit: number;
  credit: number;
}

const INITIAL_ROWS: OpeningRow[] = [
  { code: '111', name: 'Tiền mặt', debit: 500_000_000, credit: 0 },
  { code: '156', name: 'Hàng hóa', debit: 500_000_000, credit: 0 },
  { code: '411', name: 'Vốn đầu tư của chủ sở hữu', debit: 0, credit: 1_000_000_000 },
];

export function isOpeningBalanced(rows: Array<{ debit: number; credit: number }>): boolean {
  const totalDebit = rows.reduce((sum, r) => sum + r.debit, 0);
  const totalCredit = rows.reduce((sum, r) => sum + r.credit, 0);
  return totalDebit === totalCredit;
}

export function OpeningBalancesPage() {
  const [rows, setRows] = useState<OpeningRow[]>(INITIAL_ROWS);
  const saveMutation = useMutation({
    mutationFn: () =>
      setupApi.saveOpeningBalances(
        rows.map((r) => ({ code: r.code, debit: String(r.debit), credit: String(r.credit) })),
      ),
    onSuccess: () => void message.success('Đã lưu số dư đầu kỳ'),
    onError: (err: Error) => void message.error(err.message),
  });

  const totalDebit = rows.reduce((sum, r) => sum + r.debit, 0);
  const totalCredit = rows.reduce((sum, r) => sum + r.credit, 0);
  const isBalanced = totalDebit === totalCredit;

  const updateAmount = (code: string, field: 'debit' | 'credit', value: number | null) => {
    setRows((prev) =>
      prev.map((r) => (r.code === code ? { ...r, [field]: value ?? 0 } : r)),
    );
  };

  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Số dư Đầu kỳ</Typography.Title>}
      extra={
        <Button
          type="primary"
          disabled={!isBalanced}
          loading={saveMutation.isPending}
          onClick={() => saveMutation.mutate()}
        >
          Lưu số dư
        </Button>
      }
    >
      <Alert
        type={isBalanced ? 'success' : 'error'}
        showIcon
        style={{ marginBottom: 16 }}
        message={
          isBalanced
            ? `Cân đối: Tổng Nợ (${totalDebit.toLocaleString('vi-VN')} đ) = Tổng Có (${totalCredit.toLocaleString('vi-VN')} đ)`
            : `Chênh lệch: Tổng Nợ (${totalDebit.toLocaleString('vi-VN')} đ) ≠ Tổng Có (${totalCredit.toLocaleString('vi-VN')} đ)`
        }
      />
      <Table
        rowKey="code"
        dataSource={rows}
        pagination={false}
        columns={[
          { title: 'Số TK', dataIndex: 'code', key: 'code', width: 100 },
          { title: 'Tên tài khoản', dataIndex: 'name', key: 'name' },
          {
            title: 'Dư Nợ đầu kỳ',
            dataIndex: 'debit',
            key: 'debit',
            render: (val: number, record) => (
              <InputNumber
                min={0}
                value={val}
                style={{ width: 180 }}
                onChange={(v) => updateAmount(record.code, 'debit', v)}
              />
            ),
          },
          {
            title: 'Dư Có đầu kỳ',
            dataIndex: 'credit',
            key: 'credit',
            render: (val: number, record) => (
              <InputNumber
                min={0}
                value={val}
                style={{ width: 180 }}
                onChange={(v) => updateAmount(record.code, 'credit', v)}
              />
            ),
          },
        ]}
      />
    </Card>
  );
}
