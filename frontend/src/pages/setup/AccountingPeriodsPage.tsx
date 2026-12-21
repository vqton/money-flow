import { Button, Card, Table, Typography, message } from 'antd';
import { useMutation, useQueryClient } from '@tanstack/react-query';
import { setupApi } from '../../api/client';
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
  const queryClient = useQueryClient();
  const closeMutation = useMutation({
    mutationFn: (code: string) => setupApi.closePeriod(code),
    onSuccess: async (_, code) => {
      await queryClient.invalidateQueries({ queryKey: ['accounting', 'periods'] });
      onTogglePeriod(code);
      void message.success(`Đã khóa sổ kỳ ${code}`);
    },
    onError: (err: Error) => {
      void message.error(err.message);
    },
  });
  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Kỳ kế toán</Typography.Title>}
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
            render: (_, record) =>
              record.is_closed ? (
                <Typography.Text type="secondary">Đã khóa sổ</Typography.Text>
              ) : (
                <Button
                  type="link"
                  loading={closeMutation.isPending}
                  onClick={() => closeMutation.mutate(record.period_code)}
                >
                  Khóa sổ kỳ
                </Button>
              ),
          },
        ]}
      />
    </Card>
  );
}
