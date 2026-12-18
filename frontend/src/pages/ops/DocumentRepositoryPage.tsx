import { Button, Card, Table, Typography, message } from 'antd';
import { UploadOutlined } from '@ant-design/icons';

export function DocumentRepositoryPage() {
  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Kho Tài liệu & Chứng từ gốc</Typography.Title>}
      extra={
        <Button type="primary" icon={<UploadOutlined />} onClick={() => void message.info('Chọn tệp PDF/ảnh để tải lên')}>
          Tải lên chứng từ
        </Button>
      }
    >
      <Table
        rowKey="id"
        dataSource={[]}
        locale={{ emptyText: 'Chưa có tài liệu đính kèm trong kỳ.' }}
        columns={[
          { title: 'Tên tệp', dataIndex: 'name' },
          { title: 'Loại', dataIndex: 'kind', width: 120 },
          { title: 'Chứng từ liên kết', dataIndex: 'voucherNo', width: 150 },
          { title: 'Ngày tải', dataIndex: 'uploadedAt', width: 150 },
        ]}
      />
    </Card>
  );
}
