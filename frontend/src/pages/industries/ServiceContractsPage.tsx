import { Button, Card, Table, Tag, Typography, message } from 'antd';
import { PlusOutlined } from '@ant-design/icons';

export function ServiceContractsPage() {
  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Hợp đồng & Doanh thu Dịch vụ</Typography.Title>}
      extra={
        <Button type="primary" icon={<PlusOutlined />} onClick={() => void message.info('Mở form thêm hợp đồng dịch vụ')}>
          Thêm hợp đồng
        </Button>
      }
    >
      <Table
        rowKey="code"
        dataSource={[]}
        locale={{ emptyText: 'Chưa có hợp đồng dịch vụ.' }}
        columns={[
          { title: 'Mã HĐ', dataIndex: 'code', width: 120 },
          { title: 'Khách hàng', dataIndex: 'customer' },
          { title: 'Nội dung dịch vụ', dataIndex: 'scope' },
          { title: 'Giá trị HĐ', dataIndex: 'value', align: 'right' },
          { title: 'Trạng thái', dataIndex: 'status', render: (s: string) => <Tag>{s}</Tag> },
        ]}
      />
    </Card>
  );
}
