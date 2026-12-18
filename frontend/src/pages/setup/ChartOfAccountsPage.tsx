import { useState } from 'react';
import { Card, Input, Table, Typography } from 'antd';

interface AccountRow {
  code: string;
  name: string;
  nature: string;
}

const DEFAULT_ACCOUNTS: AccountRow[] = [
  { code: '111', name: 'Tiền mặt', nature: 'Dư Nợ' },
  { code: '112', name: 'Tiền gửi ngân hàng', nature: 'Dư Nợ' },
  { code: '131', name: 'Phải thu của khách hàng', nature: 'Lưỡng tính' },
  { code: '133', name: 'Thuế GTGT được khấu trừ', nature: 'Dư Nợ' },
  { code: '156', name: 'Hàng hóa', nature: 'Dư Nợ' },
  { code: '331', name: 'Phải trả cho người bán', nature: 'Lưỡng tính' },
  { code: '3331', name: 'Thuế GTGT phải nộp', nature: 'Dư Có' },
  { code: '411', name: 'Vốn đầu tư của chủ sở hữu', nature: 'Dư Có' },
  { code: '511', name: 'Doanh thu bán hàng và cung cấp dịch vụ', nature: 'Không có số dư' },
  { code: '632', name: 'Giá vốn hàng bán', nature: 'Không có số dư' },
  { code: '642', name: 'Chi phí quản lý doanh nghiệp', nature: 'Không có số dư' },
];

export function ChartOfAccountsPage() {
  const [search, setSearch] = useState('');

  const filtered = DEFAULT_ACCOUNTS.filter(
    (a) =>
      a.code.includes(search.trim()) ||
      a.name.toLowerCase().includes(search.trim().toLowerCase()),
  );

  return (
    <Card title={<Typography.Title level={4} style={{ margin: 0 }}>Hệ thống Tài khoản</Typography.Title>}>
      <Input.Search
        placeholder="Tìm theo số tài khoản hoặc tên..."
        allowClear
        value={search}
        onChange={(e) => setSearch(e.target.value)}
        style={{ width: 320, marginBottom: 16 }}
      />
      <Table
        rowKey="code"
        dataSource={filtered}
        pagination={false}
        columns={[
          { title: 'Số TK', dataIndex: 'code', key: 'code', width: 120 },
          { title: 'Tên tài khoản', dataIndex: 'name', key: 'name' },
          { title: 'Tính chất', dataIndex: 'nature', key: 'nature', width: 180 },
        ]}
      />
    </Card>
  );
}
