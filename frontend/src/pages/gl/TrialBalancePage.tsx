import { Alert, Button, Card, Table, Typography, message } from 'antd';
import { useQuery } from '@tanstack/react-query';
import { glApi, reportingApi } from '../../api/client';
import { formatVnd, getErrorMessage, toPeriodCode } from '../reporting/format';

const fmt = (raw: string) => (Number(raw) === 0 ? '—' : formatVnd(raw));

export function TrialBalancePage({ activePeriod = '2026-12' }: { activePeriod?: string }) {
  const { data: remoteTb, isLoading, isError, error } = useQuery({
    queryKey: ['gl', 'trial-balance', activePeriod],
    queryFn: () => glApi.trialBalance(activePeriod),
    retry: false,
  });

  const data = remoteTb
    ? remoteTb.map((r) => ({
        account_code: r.account_code,
        total_debit: r.total_debit,
        total_credit: r.total_credit,
      }))
    : [];

  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Bảng cân đối tài khoản ({activePeriod})</Typography.Title>}
      extra={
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
      }
    >
      {isError && (
        <Alert type="error" showIcon style={{ marginBottom: 16 }} message={`Không tải được Bảng cân đối tài khoản: ${(error as Error).message}`} />
      )}
      <Table
        rowKey="account_code"
        loading={isLoading}
        dataSource={data}
        pagination={false}
        columns={[
          { title: 'Số TK', dataIndex: 'account_code', key: 'account_code', width: 120 },
          { title: 'Phát sinh Nợ (VND)', dataIndex: 'total_debit', key: 'total_debit', align: 'right', render: fmt },
          { title: 'Phát sinh Có (VND)', dataIndex: 'total_credit', key: 'total_credit', align: 'right', render: fmt },
        ]}
      />
    </Card>
  );
}
