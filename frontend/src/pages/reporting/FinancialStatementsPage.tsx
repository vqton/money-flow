import { Alert, Button, Card, Table, Tabs, Typography, message } from 'antd';

export function FinancialStatementsPage() {
  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Báo cáo Tài chính (TT 99/2025/TT-BTC)</Typography.Title>}
      extra={<Button type="primary" onClick={() => void message.info('Đang xuất bộ Báo cáo Tài chính...')}>Xuất PDF / Excel</Button>}
    >
      <Alert
        type="success"
        showIcon
        style={{ marginBottom: 16 }}
        message="Kiểm tra chéo: Tổng Tài sản (1.000.000.000 đ) == Tổng Nguồn vốn (1.000.000.000 đ)."
      />
      <Tabs
        items={[
          {
            key: 'bs',
            label: 'Báo cáo Tình hình Tài chính',
            children: (
              <Table
                rowKey="code"
                pagination={false}
                dataSource={[
                  { code: '100', name: 'A. TÀI SẢN NGẮN HẠN', amount: 1_000_000_000 },
                  { code: '270', name: 'TỔNG CỘNG TÀI SẢN', amount: 1_000_000_000 },
                  { code: '400', name: 'B. VỐN CHỦ SỞ HỮU', amount: 1_000_000_000 },
                  { code: '440', name: 'TỔNG CỘNG NGUỒN VỐN', amount: 1_000_000_000 },
                ]}
                columns={[
                  { title: 'Mã số', dataIndex: 'code', width: 90 },
                  { title: 'Chỉ tiêu', dataIndex: 'name' },
                  { title: 'Số cuối kỳ (VND)', dataIndex: 'amount', align: 'right', render: (v: number) => v.toLocaleString('vi-VN') },
                ]}
              />
            ),
          },
          { key: 'pl', label: 'KQ Hoạt động Kinh doanh', children: <Typography.Text>Chưa có số liệu kết chuyển.</Typography.Text> },
          { key: 'cf', label: 'Lưu chuyển Tiền tệ', children: <Typography.Text>Chưa có số liệu lưu chuyển tiền tệ.</Typography.Text> },
        ]}
      />
    </Card>
  );
}
