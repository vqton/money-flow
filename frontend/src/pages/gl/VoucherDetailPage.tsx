import { useState } from 'react';
import { Button, Card, Descriptions, Input, Popconfirm, Space, Typography, message } from 'antd';
import { PrinterOutlined } from '@ant-design/icons';
import { useMutation, useQueryClient } from '@tanstack/react-query';
import { glApi } from '../../api/client';
import { PrintableVoucherModal } from '../../components/PrintableVoucherModal';
import { StatusBadge } from '../../components/StatusBadge';
import type { VoucherSummary } from './VoucherListPage';

export interface VoucherDetailPageProps {
  voucher: VoucherSummary | undefined;
  canVoid?: boolean;
  onBack: () => void;
}

export function VoucherDetailPage({ voucher, canVoid = true, onBack }: VoucherDetailPageProps) {
  const queryClient = useQueryClient();
  const [voidReason, setVoidReason] = useState('Hủy chứng từ theo yêu cầu kế toán');
  const [printOpen, setPrintOpen] = useState(false);
  const voidMutation = useMutation({
    mutationFn: (id: number) => glApi.voidVoucher(id, voidReason.trim() || 'Hủy chứng từ'),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ['gl', 'vouchers'] });
      void message.success('Đã hủy chứng từ (Void)');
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
            Chứng từ {voucher.voucherNumber}
          </Typography.Title>
          <StatusBadge status={voucher.status} />
        </Space>
      }
      extra={
        <Space>
          <Button icon={<PrinterOutlined />} onClick={() => setPrintOpen(true)}>
            In chứng từ
          </Button>
          <Button onClick={onBack}>Quay lại</Button>
          {canVoid && voucher.status === 'POSTED' && (
            <Popconfirm
              title="Xác nhận hủy chứng từ này?"
              description={
                <Input
                  value={voidReason}
                  onChange={(e) => setVoidReason(e.target.value)}
                  placeholder="Lý do hủy chứng từ..."
                  style={{ width: 260, marginTop: 8 }}
                />
              }
              okText="Xác nhận hủy (Void)"
              cancelText="Đóng"
              onConfirm={() => voidMutation.mutate(voucher.id)}
            >
              <Button danger loading={voidMutation.isPending}>
                Hủy chứng từ (Void)
              </Button>
            </Popconfirm>
          )}
        </Space>
      }
    >
      <Descriptions bordered column={2}>
        <Descriptions.Item label="Số chứng từ">{voucher.voucherNumber}</Descriptions.Item>
        <Descriptions.Item label="Ngày hạch toán">{voucher.postingDate}</Descriptions.Item>
        <Descriptions.Item label="Kỳ kế toán">{voucher.periodCode}</Descriptions.Item>
        <Descriptions.Item label="Diễn giải">{voucher.description}</Descriptions.Item>
      </Descriptions>
      <PrintableVoucherModal open={printOpen} voucher={voucher} onClose={() => setPrintOpen(false)} />
    </Card>
  );
}
