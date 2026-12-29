import { useState } from 'react';
import { Alert, Button, Card, Space, Switch, Table, Tag, Typography, message } from 'antd';
import { ReloadOutlined } from '@ant-design/icons';
import { useQuery } from '@tanstack/react-query';
import { glApi, reportingApi } from '../../api/client';
import {
  addDecimalStrings,
  formatVnd,
  getErrorMessage,
  isZeroDecimal,
  subDecimalStrings,
  toPeriodCode,
} from '../reporting/format';

const fmt = (raw: string) => (isZeroDecimal(raw) ? '—' : formatVnd(raw));

export interface TrialBalancePageProps {
  activePeriod?: string;
  regimeCode?: string;
}

export function TrialBalancePage({
  activePeriod = '2026-12',
  regimeCode = 'TT99_2025',
}: TrialBalancePageProps) {
  const [hideZeroAccounts, setHideZeroAccounts] = useState(false);
  const { data: remoteTb, isLoading, isFetching, isError, error, refetch } = useQuery({
    queryKey: ['gl', 'trial-balance', activePeriod],
    queryFn: () => glApi.trialBalance(activePeriod),
    retry: false,
  });

  const rawRows = (remoteTb ?? []).map((r) => ({
    account_code: r.account_code,
    total_debit: r.total_debit,
    total_credit: r.total_credit,
  }));

  const data = hideZeroAccounts
    ? rawRows.filter((r) => !isZeroDecimal(r.total_debit) || !isZeroDecimal(r.total_credit))
    : rawRows;

  const totalDebit = rawRows.reduce((acc, r) => addDecimalStrings(acc, r.total_debit), '0');
  const totalCredit = rawRows.reduce((acc, r) => addDecimalStrings(acc, r.total_credit), '0');
  const isBalanced = isZeroDecimal(subDecimalStrings(totalDebit, totalCredit));
  const isTt133 = regimeCode === 'TT133_2016';

  return (
    <Card
      title={
        <Space wrap size="small">
          <Typography.Title level={4} style={{ margin: 0 }}>
            Bảng cân đối tài khoản ({activePeriod})
          </Typography.Title>
          <Tag color={isTt133 ? 'purple' : 'blue'}>
            {isTt133 ? 'F01-DNN · TT133/2016' : 'CĐTK · TT99/2025'}
          </Tag>
          {rawRows.length > 0 && (
            <Tag color={isBalanced ? 'green' : 'red'}>
              {isBalanced ? 'Cân đối Nợ = Có' : 'Lệch Nợ ≠ Có'}
            </Tag>
          )}
        </Space>
      }
      styles={{
        header: { flexWrap: 'wrap', gap: 8, paddingTop: 12, paddingBottom: 12 },
        title: { flex: '1 1 auto', overflow: 'visible', whiteSpace: 'normal' },
      }}
      extra={
        <Space wrap>
          <Space size={4}>
            <Typography.Text type="secondary">Ẩn TK = 0</Typography.Text>
            <Switch size="small" checked={hideZeroAccounts} onChange={setHideZeroAccounts} />
          </Space>
          <Button icon={<ReloadOutlined />} loading={isFetching} onClick={() => void refetch()}>
            Nạp lại
          </Button>
          <Button
            onClick={() => {
              void reportingApi
                .downloadExcel('trial-balance', { period_code: toPeriodCode(activePeriod) })
                .then(() => message.success('Đã xuất Bảng cân đối TK (.xlsx)'))
                .catch((err) => message.error(getErrorMessage(err)));
            }}
          >
            Xuất Excel
          </Button>
        </Space>
      }
    >
      {isError && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Không tải được Bảng cân đối tài khoản: ${getErrorMessage(error)}`}
        />
      )}
      <Table
        rowKey="account_code"
        size="small"
        loading={isLoading}
        dataSource={data}
        pagination={false}
        columns={[
          { title: 'Số TK', dataIndex: 'account_code', key: 'account_code', width: 120 },
          {
            title: 'Phát sinh Nợ (VND)',
            dataIndex: 'total_debit',
            key: 'total_debit',
            align: 'right',
            render: fmt,
          },
          {
            title: 'Phát sinh Có (VND)',
            dataIndex: 'total_credit',
            key: 'total_credit',
            align: 'right',
            render: fmt,
          },
        ]}
        summary={() =>
          rawRows.length > 0 ? (
            <Table.Summary.Row>
              <Table.Summary.Cell index={0}>
                <Typography.Text strong>Tổng cộng</Typography.Text>
              </Table.Summary.Cell>
              <Table.Summary.Cell index={1} align="right">
                <Typography.Text strong>{formatVnd(totalDebit)}</Typography.Text>
              </Table.Summary.Cell>
              <Table.Summary.Cell index={2} align="right">
                <Typography.Text strong>{formatVnd(totalCredit)}</Typography.Text>
              </Table.Summary.Cell>
            </Table.Summary.Row>
          ) : null
        }
      />
    </Card>
  );
}
