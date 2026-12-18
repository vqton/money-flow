import { Button, Card, Table, Tag, Typography, message } from 'antd';
import { PlusOutlined } from '@ant-design/icons';

export function ConstructionProjectsPage() {
  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Công trình & Hợp đồng Xây lắp</Typography.Title>}
      extra={
        <Button type="primary" icon={<PlusOutlined />} onClick={() => void message.info('Mở form thêm công trình')}>
          Thêm công trình
        </Button>
      }
    >
      <Table
        rowKey="code"
        dataSource={[]}
        locale={{ emptyText: 'Chưa có công trình xây lắp.' }}
        columns={[
          { title: 'Mã CT', dataIndex: 'code', width: 120 },
          { title: 'Tên công trình', dataIndex: 'name' },
          { title: 'Giá trị HĐ', dataIndex: 'contractValue', align: 'right' },
          { title: 'Chi phí 154', dataIndex: 'wipCost', align: 'right' },
          { title: 'Trạng thái', dataIndex: 'status', render: (s: string) => <Tag>{s}</Tag> },
        ]}
      />
    </Card>
  );
}
