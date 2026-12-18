import { Button, Card, Table, Tabs, Typography, message } from 'antd';

export function ArApSummaryPage() {
  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Tổng hợp & Tuổi nợ Phải thu / Phải trả</Typography.Title>}
      extra={<Button onClick={() => void message.info('Đang xuất bảng tổng hợp công nợ Excel...')}>Xuất Excel</Button>}
    >
      <Tabs
        items={[
          {
            key: 'ar',
            label: 'Phải thu khách hàng (131)',
            children: (
              <Table
                rowKey="code"
                pagination={false}
                dataSource={[
                  { code: 'KH001', name: 'Cty TNHH Thương mại An Bình', closing: 88_000_000, overdue: 0 },
                ]}
                columns={[
                  { title: 'Mã KH', dataIndex: 'code', width: 110 },
                  { title: 'Tên khách hàng', dataIndex: 'name' },
                  { title: 'Dư cuối kỳ', dataIndex: 'closing', align: 'right', render: (v: number) => v.toLocaleString('vi-VN') },
                  { title: 'Quá hạn >30 ngày', dataIndex: 'overdue', align: 'right', render: (v: number) => v.toLocaleString('vi-VN') },
                ]}
              />
            ),
          },
          {
            key: 'ap',
            label: 'Phải trả người bán (331)',
            children: (
              <Table
                rowKey="code"
                pagination={false}
                dataSource={[
                  { code: 'NCC001', name: 'Cty CP Phân phối Nam Việt', closing: 110_000_000, overdue: 0 },
                ]}
                columns={[
                  { title: 'Mã NCC', dataIndex: 'code', width: 110 },
                  { title: 'Tên nhà cung cấp', dataIndex: 'name' },
                  { title: 'Dư cuối kỳ', dataIndex: 'closing', align: 'right', render: (v: number) => v.toLocaleString('vi-VN') },
                  { title: 'Quá hạn >30 ngày', dataIndex: 'overdue', align: 'right', render: (v: number) => v.toLocaleString('vi-VN') },
                ]}
              />
            ),
          },
        ]}
      />
    </Card>
  );
}
