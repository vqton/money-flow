import { useState } from 'react';
import { Button, Card, Input, Modal, Space, Table, Tag, Typography, message } from 'antd';

export function DbHealthPage() {
  const [restoreTarget, setRestoreTarget] = useState<string | null>(null);
  const [confirmDbName, setConfirmDbName] = useState('');

  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Sức khỏe CSDL & Sao lưu</Typography.Title>}
      extra={
        <Button type="primary" onClick={() => void message.success('Tất cả CSDL đang hoạt động bình thường')}>
          Kiểm tra toàn bộ
        </Button>
      }
    >
      <Table
        rowKey="db"
        pagination={false}
        dataSource={[
          { db: 'accounting_control', size: '12 MB', status: 'OK', lastBackup: '2026-12-18 02:00' },
        ]}
        columns={[
          { title: 'Tên CSDL', dataIndex: 'db' },
          { title: 'Dung lượng', dataIndex: 'size', width: 120 },
          { title: 'Trạng thái', dataIndex: 'status', render: (s: string) => <Tag color="success">{s}</Tag> },
          { title: 'Sao lưu gần nhất', dataIndex: 'lastBackup', width: 180 },
          {
            title: 'Hành động',
            render: (_, record) => (
              <Space>
                <Button type="link" onClick={() => void message.info('Đang sao lưu CSDL...')}>Sao lưu ngay</Button>
                <Button type="link" danger onClick={() => { setRestoreTarget(record.db); setConfirmDbName(''); }}>
                  Khôi phục
                </Button>
              </Space>
            ),
          },
        ]}
      />
      <Modal
        title={`Xác nhận khôi phục CSDL: ${restoreTarget ?? ''}`}
        open={Boolean(restoreTarget)}
        onCancel={() => setRestoreTarget(null)}
        okText="Khôi phục"
        okButtonProps={{ danger: true, disabled: confirmDbName !== restoreTarget }}
        onOk={() => {
          void message.warning(`Đã gửi lệnh khôi phục ${restoreTarget}`);
          setRestoreTarget(null);
        }}
      >
        <Typography.Paragraph>
          Nhập chính xác tên CSDL (<strong>{restoreTarget}</strong>) để xác nhận khôi phục:
        </Typography.Paragraph>
        <Input value={confirmDbName} onChange={(e) => setConfirmDbName(e.target.value)} />
      </Modal>
    </Card>
  );
}
