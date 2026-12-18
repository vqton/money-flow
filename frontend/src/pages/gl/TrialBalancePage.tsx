import { Button, Card, Table, Typography } from 'antd';

const SAMPLE_TB = [
  { code: '111', name: 'Tiền mặt', openDebit: 500_000_000, openCredit: 0, incDebit: 0, incCredit: 2_000_000, closeDebit: 498_000_000, closeCredit: 0 },
  { code: '156', name: 'Hàng hóa', openDebit: 500_000_000, openCredit: 0, incDebit: 0, incCredit: 0, closeDebit: 500_000_000, closeCredit: 0 },
  { code: '411', name: 'Vốn đầu tư CSH', openDebit: 0, openCredit: 1_000_000_000, incDebit: 0, incCredit: 0, closeDebit: 0, closeCredit: 1_000_000_000 },
  { code: '642', name: 'Chi phí QLDN', openDebit: 0, openCredit: 0, incDebit: 2_000_000, incCredit: 0, closeDebit: 2_000_000, closeCredit: 0 },
];

const fmt = (n: number) => (n === 0 ? '—' : n.toLocaleString('vi-VN'));

export function TrialBalancePage() {
  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Bảng cân đối tài khoản</Typography.Title>}
      extra={<Button>Xuất Excel</Button>}
    >
      <Table
        rowKey="code"
        dataSource={SAMPLE_TB}
        pagination={false}
        columns={[
          { title: 'Số TK', dataIndex: 'code', key: 'code', width: 90 },
          { title: 'Tên tài khoản', dataIndex: 'name', key: 'name' },
          { title: 'Dư đầu Nợ', dataIndex: 'openDebit', align: 'right', render: fmt },
          { title: 'Dư đầu Có', dataIndex: 'openCredit', align: 'right', render: fmt },
          { title: 'PS Nợ', dataIndex: 'incDebit', align: 'right', render: fmt },
          { title: 'PS Có', dataIndex: 'incCredit', align: 'right', render: fmt },
          { title: 'Dư cuối Nợ', dataIndex: 'closeDebit', align: 'right', render: fmt },
          { title: 'Dư cuối Có', dataIndex: 'closeCredit', align: 'right', render: fmt },
        ]}
      />
    </Card>
  );
}
