import { Card, Table, Tabs, Typography } from 'antd';

const WAREHOUSES = [
  { code: 'KHO-TONG', name: 'Kho Tổng TP.HCM', address: 'Quận 1, TP.HCM', status: 'Hoạt động' },
  { code: 'KHO-HN', name: 'Kho Chi nhánh Hà Nội', address: 'Cầu Giấy, Hà Nội', status: 'Hoạt động' },
];

const UOMS = [
  { code: 'CAI', name: 'Cái' },
  { code: 'HOP', name: 'Hộp' },
  { code: 'KG', name: 'Kilogram' },
];

export function WarehousesPage() {
  return (
    <Card title={<Typography.Title level={4} style={{ margin: 0 }}>Kho hàng & Đơn vị tính</Typography.Title>}>
      <Tabs
        items={[
          {
            key: 'wh',
            label: 'Kho hàng',
            children: (
              <Table
                rowKey="code"
                dataSource={WAREHOUSES}
                pagination={false}
                columns={[
                  { title: 'Mã kho', dataIndex: 'code', key: 'code', width: 140 },
                  { title: 'Tên kho', dataIndex: 'name', key: 'name' },
                  { title: 'Địa chỉ', dataIndex: 'address', key: 'address' },
                  { title: 'Trạng thái', dataIndex: 'status', key: 'status', width: 130 },
                ]}
              />
            ),
          },
          {
            key: 'uom',
            label: 'Đơn vị tính',
            children: (
              <Table
                rowKey="code"
                dataSource={UOMS}
                pagination={false}
                columns={[
                  { title: 'Mã ĐVT', dataIndex: 'code', key: 'code', width: 140 },
                  { title: 'Tên ĐVT', dataIndex: 'name', key: 'name' },
                ]}
              />
            ),
          },
        ]}
      />
    </Card>
  );
}
