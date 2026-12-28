import { useState } from 'react';
import { Button, Card, Select, Space, Table, Typography, message } from 'antd';
import { reportingApi } from '../../api/client';
import { getErrorMessage } from '../reporting/format';

export function GeneralLedgerPage() {
  const [account, setAccount] = useState('111');

  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Sổ cái & Nhật ký chung</Typography.Title>}
      extra={
        <Space>
          <Button
            onClick={() => {
              void reportingApi
                .downloadExcel('nkc')
                .then(() => message.success('Đã xuất Nhật ký chung (.xlsx)'))
                .catch((err) => message.error(getErrorMessage(err)));
            }}
          >
            Xuất NKC (.xlsx)
          </Button>
          <Button
            type="primary"
            onClick={() => {
              void reportingApi
                .downloadExcel('general-ledger', { account_code: account })
                .then(() => message.success(`Đã xuất Sổ cái TK ${account} (.xlsx)`))
                .catch((err) => message.error(getErrorMessage(err)));
            }}
          >
            Xuất Sổ Cái (.xlsx)
          </Button>
        </Space>
      }
    >
      <Space style={{ marginBottom: 16 }}>
        <Select
          value={account}
          onChange={setAccount}
          style={{ width: 240 }}
          options={[
            { value: '111', label: '111 — Tiền mặt' },
            { value: '112', label: '112 — Tiền gửi ngân hàng' },
            { value: '131', label: '131 — Phải thu khách hàng' },
            { value: '156', label: '156 — Hàng hóa' },
            { value: '331', label: '331 — Phải trả người bán' },
          ]}
        />
      </Space>
      <Table
        rowKey="id"
        dataSource={[]}
        locale={{ emptyText: `Chưa có phát sinh cho TK ${account} trong kỳ` }}
        columns={[
          { title: 'Ngày HT', dataIndex: 'date', key: 'date', width: 110 },
          { title: 'Số CT', dataIndex: 'voucherNo', key: 'voucherNo', width: 120 },
          { title: 'Diễn giải', dataIndex: 'description', key: 'description' },
          { title: 'TK Đối ứng', dataIndex: 'offsetAccount', key: 'offsetAccount', width: 110 },
          { title: 'Phát sinh Nợ', dataIndex: 'debit', key: 'debit', align: 'right' },
          { title: 'Phát sinh Có', dataIndex: 'credit', key: 'credit', align: 'right' },
        ]}
      />
    </Card>
  );
}
