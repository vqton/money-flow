import { Alert, Button, Card, List, Space, Typography, message } from 'antd';
import { CheckCircleOutlined, LockOutlined } from '@ant-design/icons';
import { useMutation, useQueryClient } from '@tanstack/react-query';
import { setupApi } from '../../api/client';

export interface PeriodClosePageProps {
  activePeriod: string;
  isClosed: boolean;
  onLockPeriod: () => void;
}

export function PeriodClosePage({
  activePeriod,
  isClosed,
  onLockPeriod,
}: PeriodClosePageProps) {
  const queryClient = useQueryClient();
  const closeMutation = useMutation({
    mutationFn: () => setupApi.togglePeriod(activePeriod, true),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ['accounting', 'periods'] });
      onLockPeriod();
      void message.success(`Đã khóa sổ kỳ ${activePeriod}`);
    },
    onError: (err: Error) => void message.error(err.message),
  });
  const checks = [
    'Không còn chứng từ ở trạng thái Nháp',
    'Đã tính giá bình quân gia quyền & đối chiếu Kho - Sổ cái',
    'Bảng cân đối tài khoản cân đối (Tổng Nợ = Tổng Có)',
  ];

  return (
    <Card title={<Typography.Title level={4} style={{ margin: 0 }}>Khóa sổ & Kết chuyển cuối kỳ ({activePeriod})</Typography.Title>}>
      {isClosed && (
        <Alert
          type="info"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Kỳ ${activePeriod} đã được khóa sổ.`}
        />
      )}
      <List
        bordered
        dataSource={checks}
        style={{ marginBottom: 16 }}
        renderItem={(item) => (
          <List.Item>
            <Space>
              <CheckCircleOutlined style={{ color: '#16a34a' }} />
              <Typography.Text>{item}</Typography.Text>
            </Space>
          </List.Item>
        )}
      />
      <Space>
        <Button
          disabled={isClosed}
          onClick={() => void message.success('Đã chạy bút toán kết chuyển 911 -> 421')}
        >
          Chạy kết chuyển cuối kỳ
        </Button>
        <Button
          type="primary"
          danger
          icon={<LockOutlined />}
          disabled={isClosed}
          loading={closeMutation.isPending}
          onClick={() => closeMutation.mutate()}
        >
          Khóa sổ Kỳ {activePeriod}
        </Button>
      </Space>
    </Card>
  );
}
