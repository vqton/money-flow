import { Button, Card, Table, Typography } from 'antd';
import { useQuery } from '@tanstack/react-query';
import { glApi } from '../../api/client';

const SAMPLE_TB = [
  { code: '111', name: 'Tiền mặt', openDebit: 500_000_000, openCredit: 0, incDebit: 0, incCredit: 2_000_000, closeDebit: 498_000_000, closeCredit: 0 },
  { code: '156', name: 'Hàng hóa', openDebit: 500_000_000, openCredit: 0, incDebit: 0, incCredit: 0, closeDebit: 500_000_000, closeCredit: 0 },
  { code: '411', name: 'Vốn đầu tư CSH', openDebit: 0, openCredit: 1_000_000_000, incDebit: 0, incCredit: 0, closeDebit: 0, closeCredit: 1_000_000_000 },
  { code: '642', name: 'Chi phí QLDN', openDebit: 0, openCredit: 0, incDebit: 2_000_000, incCredit: 0, closeDebit: 2_000_000, closeCredit: 0 },
];

const fmt = (n: number) => (n === 0 ? '—' : n.toLocaleString('vi-VN'));

export function TrialBalancePage({ activePeriod = '12/2026' }: { activePeriod?: string }) {
  const { data: remoteTb, isLoading } = useQuery({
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
    : SAMPLE_TB;

  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Bảng cân đối tài khoản ({activePeriod})</Typography.Title>}
      extra={<Button>Xuất Excel</Button>}
    >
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
