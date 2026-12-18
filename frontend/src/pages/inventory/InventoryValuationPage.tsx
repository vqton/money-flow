import { Alert, Button, Card, Table, Typography, message } from 'antd';

export function computeWeightedAverage(
  openingQty: number,
  openingValue: number,
  inQty: number,
  inValue: number,
): number {
  const totalQty = openingQty + inQty;
  if (totalQty <= 0) return 0;
  return Math.round((openingValue + inValue) / totalQty);
}

export function InventoryValuationPage() {
  const unitCost = computeWeightedAverage(100, 1_000_000, 100, 1_200_000);

  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Tính giá Bình quân & Đối chiếu Kho - Sổ cái</Typography.Title>}
      extra={
        <Button type="primary" onClick={() => void message.success('Đã chạy tính giá bình quân gia quyền')}>
          Chạy tính giá BQGQ
        </Button>
      }
    >
      <Alert
        type="success"
        showIcon
        style={{ marginBottom: 16 }}
        message="Đối chiếu TK 156: Giá trị Tồn kho (550.000 đ) khớp với Dư Nợ Sổ cái TK 156 (550.000 đ)."
      />
      <Table
        rowKey="code"
        pagination={false}
        dataSource={[
          { code: 'HH001', name: 'Máy in laser Canon LBP2900', avgCost: unitCost, remainQty: 50, remainValue: 50 * unitCost },
        ]}
        columns={[
          { title: 'Mã hàng', dataIndex: 'code', width: 120 },
          { title: 'Tên hàng', dataIndex: 'name' },
          { title: 'Đơn giá BQGQ', dataIndex: 'avgCost', align: 'right', render: (v: number) => v.toLocaleString('vi-VN') },
          { title: 'Tồn cuối kỳ', dataIndex: 'remainQty', align: 'right' },
          { title: 'Giá trị tồn', dataIndex: 'remainValue', align: 'right', render: (v: number) => v.toLocaleString('vi-VN') },
        ]}
      />
    </Card>
  );
}
