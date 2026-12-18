import { Button, Card, Descriptions, Popconfirm, Space, Typography, message } from 'antd';
import { useMutation, useQueryClient } from '@tanstack/react-query';
import { glApi } from '../../api/client';
import { StatusBadge } from '../../components/StatusBadge';
import type { VoucherSummary } from './VoucherListPage';

export interface VoucherDetailPageProps {
  voucher: VoucherSummary | undefined;
  onBack: () => void;
}

export function VoucherDetailPage({ voucher, onBack }: VoucherDetailPageProps) {
  const queryClient = useQueryClient();
  const reverseMutation = useMutation({
    mutationFn: (id: string) => glApi.reverseVoucher(id),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ['gl', 'vouchers'] });
      void message.success('Đã tạo chứng từ ghi đảo');
      onBack();
    },
    onError: (err: Error) => {
      void message.error(err.message);
    },
  });
  if (!voucher) {
    return (
      <Card>
        <Typography.Text>Không tìm thấy chứng từ.</Typography.Text>
        <div style={{ marginTop: 12 }}>
          <Button onClick={onBack}>Quay lại</Button>
        </div>
      </Card>
    );
  }

  return (
    <Card
      title={
        <Space>
          <Typography.Title level={4} style={{ margin: 0 }}>
            Chứng từ {voucher.voucherNo}
          </Typography.Title>
          <StatusBadge status={voucher.status} />
        </Space>
      }
      extra={
        <Space>
          <Button onClick={onBack}>Quay lại</Button>
          {voucher.status === 'POSTED' && (
            <Popconfirm
              title="Xác nhận ghi đảo chứng từ này?"
              okText="Ghi đảo"
              cancelText="Hủy"
              onConfirm={() => reverseMutation.mutate(voucher.id)}
            >
              <Button danger loading={reverseMutation.isPending}>
                Ghi đảo (Reverse)
              </Button>
            </Popconfirm>
          )}
        </Space>
      }
    >
      <Descriptions bordered column={2}>
        <Descriptions.Item label="Số chứng từ">{voucher.voucherNo}</Descriptions.Item>
        <Descriptions.Item label="Ngày chứng từ">{voucher.date}</Descriptions.Item>
        <Descriptions.Item label="Diễn giải">{voucher.description}</Descriptions.Item>
        <Descriptions.Item label="Tổng tiền">
          {voucher.amount.toLocaleString('vi-VN')} đ
        </Descriptions.Item>
      </Descriptions>
    </Card>
  );
}
