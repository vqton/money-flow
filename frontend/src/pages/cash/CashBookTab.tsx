import { useEffect, useMemo, useState } from 'react';
import { Alert, Button, Input, Select, Space, Table, Typography } from 'antd';
import { PrinterOutlined } from '@ant-design/icons';
import { useQuery } from '@tanstack/react-query';
import {
  cashHubApi,
  setupApi,
  type AccountDto,
  type CashBookDto,
  type CashBookRowDto,
} from '../../api/client';
import { formatVnd, getErrorMessage, toPeriodCode } from '../reporting/format';

export function CashBookView({ book }: { book: CashBookDto }) {
  return (
    <Space direction="vertical" style={{ width: '100%' }}>
      <Typography.Text>
        Số dư đầu kỳ: <b>{formatVnd(book.opening)}</b> · Số dư cuối kỳ: <b>{formatVnd(book.closing)}</b>
      </Typography.Text>
      <Table<CashBookRowDto>
        rowKey="voucher_id"
        size="small"
        pagination={false}
        scroll={{ x: 'max-content' }}
        dataSource={book.rows}
        locale={{ emptyText: 'Không phát sinh trong kỳ.' }}
        columns={[
          { title: 'Ngày CT', dataIndex: 'posting_date', width: 110 },
          { title: 'Số CT', dataIndex: 'voucher_number', width: 130 },
          { title: 'Diễn giải', dataIndex: 'description' },
          { title: 'Thu', dataIndex: 'receipt', align: 'right', render: (v: string) => formatVnd(v) },
          { title: 'Chi', dataIndex: 'payment', align: 'right', render: (v: string) => formatVnd(v) },
          { title: 'Tồn', dataIndex: 'balance', align: 'right', render: (v: string) => formatVnd(v) },
        ]}
      />
    </Space>
  );
}

export function CashBookTab({ defaultPeriod }: { defaultPeriod: string }) {
  const [account, setAccount] = useState('');
  const [period, setPeriod] = useState(
    () => toPeriodCode(defaultPeriod) || new Date().toLocaleDateString('en-CA').slice(0, 7),
  );

  useEffect(() => {
    const normalized = toPeriodCode(defaultPeriod);
    if (normalized) setPeriod(normalized);
  }, [defaultPeriod]);

  const accountsQuery = useQuery({
    queryKey: ['accounting', 'accounts'],
    queryFn: setupApi.listAccounts,
    retry: false,
  });

  const cashBankAccounts: AccountDto[] = useMemo(() => {
    const list = Array.isArray(accountsQuery.data) ? accountsQuery.data : [];
    return list.filter(
      (a) =>
        a.is_active &&
        a.is_detail &&
        (a.account_code.startsWith('111') || a.account_code.startsWith('112')),
    );
  }, [accountsQuery.data]);

  const activeAccount =
    account ||
    cashBankAccounts.find((a) => a.account_code === '1111')?.account_code ||
    cashBankAccounts[0]?.account_code ||
    '1111';

  const query = useQuery({
    queryKey: ['cash', 'book', activeAccount, period],
    queryFn: () => cashHubApi.book(activeAccount, period),
    enabled: Boolean(activeAccount && period),
    retry: false,
  });

  return (
    <Space direction="vertical" style={{ width: '100%' }} size="middle">
      <Space wrap>
        <Typography.Text strong>Sổ quỹ tiền mặt (S07-DN) / Sổ tiền gửi NH (S08-DN)</Typography.Text>
        <Select
          value={activeAccount}
          onChange={setAccount}
          style={{ width: 240 }}
          loading={accountsQuery.isLoading}
          options={
            cashBankAccounts.length > 0
              ? cashBankAccounts.map((a) => ({
                  value: a.account_code,
                  label: `${a.account_code} — ${a.name_vi}`,
                }))
              : [
                  { value: '1111', label: '1111 — Tiền mặt VND' },
                  { value: '1121', label: '1121 — NH VND' },
                ]
          }
        />
        <Input
          style={{ width: 120 }}
          value={period}
          onChange={(e) => setPeriod(e.target.value)}
          placeholder="YYYY-MM"
        />
        <Button icon={<PrinterOutlined />} onClick={() => window.print()}>
          In sổ
        </Button>
      </Space>
      {accountsQuery.isError && (
        <Alert type="error" showIcon message={getErrorMessage(accountsQuery.error)} />
      )}
      {query.isError && <Alert type="error" showIcon message={getErrorMessage(query.error)} />}
      {query.data && <CashBookView book={query.data} />}
    </Space>
  );
}
