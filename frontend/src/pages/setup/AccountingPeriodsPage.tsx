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
  const toggleMutation = useMutation({
    mutationFn: ({ code, close }: { code: string; close: boolean }) =>
      setupApi.togglePeriod(code, close),
    onSuccess: async (_, vars) => {
      await queryClient.invalidateQueries({ queryKey: ['accounting', 'periods'] });
      onTogglePeriod(vars.code);
      void message.success(vars.close ? `Đã khóa sổ kỳ ${vars.code}` : `Đã mở khóa kỳ ${vars.code}`);
    },
    onError: (err: Error) => {
      void message.error(err.message);
    },
  });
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
              <Button
                type="link"
                loading={toggleMutation.isPending}
                onClick={() => toggleMutation.mutate({ code: record.period_code, close: !record.is_closed })}
              >
                {record.is_closed ? 'Mở khóa kỳ' : 'Khóa sổ kỳ'}
              </Button>
            ),
          },
        ]}
      />
    </Card>
  );
}
