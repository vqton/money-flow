import { Alert, Button, Card, Table, Typography, message } from 'antd';
import { useQuery } from '@tanstack/react-query';
import { glApi } from '../../api/client';

const fmt = (n: number) => (n === 0 ? '—' : n.toLocaleString('vi-VN'));

export function TrialBalancePage({ activePeriod = '12/2026' }: { activePeriod?: string }) {
  const { data: remoteTb, isLoading, isError, error } = useQuery({
    queryKey: ['gl', 'trial-balance', activePeriod],
    queryFn: () => glApi.trialBalance(activePeriod),
    retry: false,
  });

  const data = remoteTb
    ? remoteTb.map((r) => ({
        code: r.code,
        name: r.name,
        openDebit: Number(r.open_debit),
        openCredit: Number(r.open_credit),
        incDebit: Number(r.inc_debit),
        incCredit: Number(r.inc_credit),
        closeDebit: Number(r.close_debit),
        closeCredit: Number(r.close_credit),
      }))
    : [];

  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Bảng cân đối tài khoản ({activePeriod})</Typography.Title>}
      extra={<Button onClick={() => void message.info('Đang xuất Bảng cân đối tài khoản Excel...')}>Xuất Excel</Button>}
    >
      {isError && (
        <Alert type="error" showIcon style={{ marginBottom: 16 }} message={`Không tải được Bảng cân đối tài khoản: ${(error as Error).message}`} />
      )}
      <Table
        rowKey="code"
        loading={isLoading}
        dataSource={data}
        pagination={false}
        columns={[
          { title: 'Số TK', dataIndex: 'code', key: 'code', width: 90 },
          { title: 'Tên tài khoản', dataIndex: 'name', key: 'name' },
          { title: 'Dư đầu Nợ', dataIndex: 'openDebit', align: 'right', render: fmt },
          { title: 'Dư đầu Có', dataIndex: 'openCredit', align: 'right', render: fmt },
          { title: 'PS Nợ', dataIndex: 'incDebit', align: 'right', render: fmt },
          { title: 'PS Có', dataIndex: 'incCredit', align: 'right', render: fmt },
          { title: 'Dư cuối Nợ', dataIndex: 'closeDebit', align: 'right', render: fmt },
          { title: 'Dư cuối Có', dataIndex: 'closeCredit', align: 'right', render: fmt },
        ]}
      />
    </Card>
  );
}
