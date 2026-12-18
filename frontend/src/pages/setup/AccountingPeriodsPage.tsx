import { Button, Card, Table, Typography } from 'antd';
import { StatusBadge } from '../../components/StatusBadge';
import type { AccountingPeriodOption } from '../../components/PeriodSelector';

export interface AccountingPeriodsPageProps {
  periods: AccountingPeriodOption[];
  onTogglePeriod: (periodCode: string) => void;
}

export function AccountingPeriodsPage({
  periods,
  onTogglePeriod,
}: AccountingPeriodsPageProps) {
  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Kỳ kế toán</Typography.Title>}
      extra={<Button type="primary">Tạo năm tài chính</Button>}
    >
      <Table
        rowKey="period_code"
        dataSource={periods}
        pagination={false}
        columns={[
          { title: 'Kỳ kế toán', dataIndex: 'period_code', key: 'period_code' },
          {
            title: 'Trạng thái',
            dataIndex: 'is_closed',
            key: 'is_closed',
            render: (closed: boolean) => <StatusBadge status={closed ? 'CLOSED' : 'OPEN'} />,
          },
          {
            title: 'Hành động',
            key: 'action',
            render: (_, record) => (
              <Button type="link" onClick={() => onTogglePeriod(record.period_code)}>
                {record.is_closed ? 'Mở khóa kỳ' : 'Khóa sổ kỳ'}
              </Button>
            ),
          },
        ]}
      />
    </Card>
  );
}
