import { Button, Card, Descriptions, Space, Typography, message } from 'antd';
import { StatusBadge } from '../../components/StatusBadge';
import type { VoucherSummary } from './VoucherListPage';

export interface VoucherDetailPageProps {
  voucher: VoucherSummary | undefined;
  onBack: () => void;
}

export function VoucherDetailPage({ voucher, onBack }: VoucherDetailPageProps) {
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
            <Button danger onClick={() => void message.info('Đã tạo chứng từ ghi đảo')}>
              Ghi đảo (Reverse)
            </Button>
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
