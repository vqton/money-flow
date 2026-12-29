import { useState } from 'react';
import { Alert, Button, Card, Select, Space, Table, Tag, Typography, message } from 'antd';
import { useQuery } from '@tanstack/react-query';
import { glApi, reportingApi, setupApi, type GeneralLedgerEntryDto } from '../../api/client';
import { formatVnd, getErrorMessage, periodEndDate, toPeriodCode } from '../reporting/format';

export function GeneralLedgerPage({ activePeriod = '' }: { activePeriod?: string }) {
  const [account, setAccount] = useState<string>('1111');
  const periodCode = toPeriodCode(activePeriod);
  const fromDate = periodCode ? `${periodCode}-01` : undefined;
  const toDate = activePeriod ? periodEndDate(activePeriod) : undefined;

  const accountsQuery = useQuery({
    queryKey: ['accounting-accounts'],
    queryFn: () => setupApi.listAccounts(),
  });

  const ledgerQuery = useQuery({
    queryKey: ['general-ledger', account, fromDate, toDate],
    queryFn: () => glApi.generalLedger(account, fromDate, toDate),
  });

  const accountOptions = (accountsQuery.data ?? [])
    .filter((a) => a.is_active)
    .map((a) => ({
      value: a.account_code,
      label: `${a.account_code} — ${a.name_vi}`,
    }));

  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Sổ cái & Nhật ký chung</Typography.Title>}
      extra={
        <Space>
          <Button
            onClick={() => {
              void reportingApi
                .downloadExcel('nkc')
                .then(() => message.success('Đã xuất Nhật ký chung (.xlsx)'))
                .catch((err) => message.error(getErrorMessage(err)));
            }}
          >
            Xuất NKC (.xlsx)
          </Button>
          <Button
            type="primary"
            onClick={() => {
              void reportingApi
                .downloadExcel('general-ledger', { account_code: account })
                .then(() => message.success(`Đã xuất Sổ cái TK ${account} (.xlsx)`))
                .catch((err) => message.error(getErrorMessage(err)));
            }}
          >
            Xuất Sổ Cái (.xlsx)
          </Button>
        </Space>
      }
    >
      {accountsQuery.isError && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 12 }}
          message={`Không tải được danh mục tài khoản: ${getErrorMessage(accountsQuery.error)}`}
        />
      )}
      {ledgerQuery.isError && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 12 }}
          message={`Không tải được Sổ cái TK ${account}: ${getErrorMessage(ledgerQuery.error)}`}
        />
      )}
      <Space wrap style={{ marginBottom: 16 }}>
        <Select
          showSearch
          optionFilterProp="label"
          value={account}
          onChange={setAccount}
          loading={accountsQuery.isLoading}
          style={{ width: 320 }}
          options={
            accountOptions.length > 0
              ? accountOptions
              : [{ value: account, label: account }]
          }
        />
        {ledgerQuery.data && (
          <Space size="small" wrap>
            <Tag>
              Phát sinh Nợ: {formatVnd(ledgerQuery.data.period_debit)} đ
            </Tag>
            <Tag>
              Phát sinh Có: {formatVnd(ledgerQuery.data.period_credit)} đ
            </Tag>
            <Tag color="blue">
              Dư cuối Nợ: {formatVnd(ledgerQuery.data.closing_debit)} đ
            </Tag>
            <Tag color="purple">
              Dư cuối Có: {formatVnd(ledgerQuery.data.closing_credit)} đ
            </Tag>
          </Space>
        )}
      </Space>
      <Table<GeneralLedgerEntryDto & { _rowKey: string }>
        rowKey="_rowKey"
        loading={ledgerQuery.isLoading}
        dataSource={(ledgerQuery.data?.entries ?? []).map((entry, idx) => ({
          ...entry,
          _rowKey: `${entry.voucher_id}-${entry.account_code}-${idx}`,
        }))}
        pagination={{ pageSize: 20, showSizeChanger: false }}
        locale={{ emptyText: `Chưa có phát sinh cho TK ${account} trong kỳ` }}
        columns={[
          { title: 'Ngày HT', dataIndex: 'posting_date', key: 'posting_date', width: 110 },
          { title: 'Số CT', dataIndex: 'voucher_number', key: 'voucher_number', width: 140 },
          { title: 'Diễn giải', dataIndex: 'description', key: 'description' },
          { title: 'TK', dataIndex: 'account_code', key: 'account_code', width: 80 },
          {
            title: 'Phát sinh Nợ',
            dataIndex: 'debit',
            key: 'debit',
            align: 'right',
            width: 140,
            render: (v: string) => formatVnd(v),
          },
          {
            title: 'Phát sinh Có',
            dataIndex: 'credit',
            key: 'credit',
            align: 'right',
            width: 140,
            render: (v: string) => formatVnd(v),
          },
        ]}
      />
    </Card>
  );
}
