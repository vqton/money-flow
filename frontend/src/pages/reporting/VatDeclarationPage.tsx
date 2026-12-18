import { Alert, Button, Card, Table, Tabs, Typography, message } from 'antd';

export function VatDeclarationPage() {
  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Bảng kê & Tờ khai Thuế GTGT</Typography.Title>}
      extra={<Button type="primary" onClick={() => void message.info('Đang xuất tờ khai 01/GTGT...')}>Xuất Excel / XML</Button>}
    >
      <Alert
        type="info"
        showIcon
        style={{ marginBottom: 16 }}
        message="Đối chiếu TK 133 (10.000.000 đ) & TK 3331 (8.000.000 đ) — Khớp số liệu hóa đơn."
      />
      <Tabs
        items={[
          {
            key: 'in',
            label: 'Bảng kê Mua vào',
            children: (
              <Table
                rowKey="id"
                pagination={false}
                dataSource={[{ id: '1', invoiceNo: '0001234', partner: 'Cty CP Nam Việt', base: 100_000_000, vat: 10_000_000 }]}
                columns={[
                  { title: 'Số HĐ', dataIndex: 'invoiceNo', width: 120 },
                  { title: 'Người bán', dataIndex: 'partner' },
                  { title: 'Giá trị HHDV chưa thuế', dataIndex: 'base', align: 'right', render: (v: number) => v.toLocaleString('vi-VN') },
                  { title: 'Thuế GTGT', dataIndex: 'vat', align: 'right', render: (v: number) => v.toLocaleString('vi-VN') },
                ]}
              />
            ),
          },
          {
            key: 'out',
            label: 'Bảng kê Bán ra',
            children: (
              <Table
                rowKey="id"
                pagination={false}
                dataSource={[{ id: '1', invoiceNo: '0000567', partner: 'Cty TNHH An Bình', base: 80_000_000, vat: 8_000_000 }]}
                columns={[
                  { title: 'Số HĐ', dataIndex: 'invoiceNo', width: 120 },
                  { title: 'Người mua', dataIndex: 'partner' },
                  { title: 'Doanh thu chưa thuế', dataIndex: 'base', align: 'right', render: (v: number) => v.toLocaleString('vi-VN') },
                  { title: 'Thuế GTGT', dataIndex: 'vat', align: 'right', render: (v: number) => v.toLocaleString('vi-VN') },
                ]}
              />
            ),
          },
        ]}
      />
    </Card>
  );
}
