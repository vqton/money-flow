import { useState } from 'react';
import { Alert, Button, Card, Input, Space, Table, Tabs, Typography, message } from 'antd';
import { useQuery } from '@tanstack/react-query';
import {
  reportingApi,
  treasuryApi,
  type PartnerAgingRowDto,
  type PartnerBalanceDto,
} from '../../api/client';
import { formatVnd, getErrorMessage } from './format';

export function ArApSummaryPage() {
  const [asOf, setAsOf] = useState(() => new Date().toISOString().slice(0, 10));
  const { data, isLoading, isError, error } = useQuery({
    queryKey: ['reporting', 'ar-ap', 'summary'],
    queryFn: reportingApi.arApSummary,
  });
  const arAgingQuery = useQuery({
    queryKey: ['treasury', 'ar-ap', 'aging', 'CUSTOMER', asOf],
    queryFn: () => treasuryApi.arApAging('CUSTOMER', asOf),
  });
  const apAgingQuery = useQuery({
    queryKey: ['treasury', 'ar-ap', 'aging', 'SUPPLIER', asOf],
    queryFn: () => treasuryApi.arApAging('SUPPLIER', asOf),
  });

  const columns = (codeTitle: string, nameTitle: string) => [
    { title: codeTitle, dataIndex: 'code', width: 120 },
    { title: nameTitle, dataIndex: 'name' },
    { title: 'MST', dataIndex: 'tax_code', width: 140, render: (v: string | null) => v ?? '—' },
    {
      title: 'Dư cuối kỳ (VND)',
      dataIndex: 'balance',
      align: 'right' as const,
      width: 180,
      render: (v: string) => formatVnd(v),
    },
  ];

  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Tổng hợp Công nợ Phải thu / Phải trả</Typography.Title>}
      extra={
        <Button
          onClick={() => {
            void reportingApi
              .downloadExcel('ar-ap', { as_of: asOf })
              .then(() => message.success('Đã xuất Công nợ 131/331 (.xlsx)'))
              .catch((err) => message.error(getErrorMessage(err)));
          }}
        >
          Xuất Excel
        </Button>
      }
    >
      {isError && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Không tải được báo cáo công nợ: ${getErrorMessage(error)}`}
        />
      )}
      {data && (
        <Space direction="vertical" style={{ width: '100%', marginBottom: 16 }}>
          <Alert
            type={data.ar_reconciled ? 'success' : 'warning'}
            showIcon
            message={`Đối chiếu TK 131: Sổ chi tiết ${formatVnd(data.ar_subledger_total)} đ / Sổ cái ${formatVnd(data.ar_gl_balance)} đ — ${data.ar_reconciled ? 'Khớp' : 'Lệch'}`}
          />
          <Alert
            type={data.ap_reconciled ? 'success' : 'warning'}
            showIcon
            message={`Đối chiếu TK 331: Sổ chi tiết ${formatVnd(data.ap_subledger_total)} đ / Sổ cái ${formatVnd(data.ap_gl_balance)} đ — ${data.ap_reconciled ? 'Khớp' : 'Lệch'}`}
          />
        </Space>
      )}
      <Tabs
        items={[
          {
            key: 'ar',
            label: 'Phải thu khách hàng (131)',
            children: (
              <Table<PartnerBalanceDto>
                rowKey="id"
                loading={isLoading}
                pagination={false}
                dataSource={data?.ar ?? []}
                locale={{ emptyText: 'Chưa có công nợ phải thu.' }}
                columns={columns('Mã KH', 'Tên khách hàng')}
              />
            ),
          },
          {
            key: 'ap',
            label: 'Phải trả người bán (331)',
            children: (
              <Table<PartnerBalanceDto>
                rowKey="id"
                loading={isLoading}
                pagination={false}
                dataSource={data?.ap ?? []}
                locale={{ emptyText: 'Chưa có công nợ phải trả.' }}
                columns={columns('Mã NCC', 'Tên nhà cung cấp')}
              />
            ),
          },
          {
            key: 'aging',
            label: 'Tuổi nợ (Aging)',
            children: (
              <Space direction="vertical" style={{ width: '100%' }}>
                <Space>
                  <Typography.Text>Tính đến ngày:</Typography.Text>
                  <Input
                    type="date"
                    value={asOf}
                    onChange={(e) => setAsOf(e.target.value)}
                    style={{ width: 160 }}
                  />
                </Space>
                {(arAgingQuery.isError || apAgingQuery.isError) && (
                  <Alert
                    type="error"
                    showIcon
                    message={`Không tải được báo cáo tuổi nợ: ${getErrorMessage(arAgingQuery.error ?? apAgingQuery.error)}`}
                  />
                )}
                <Typography.Title level={5}>Tuổi nợ Phải thu (131)</Typography.Title>
                <Table<PartnerAgingRowDto>
                  rowKey="partner_id"
                  loading={arAgingQuery.isLoading}
                  pagination={false}
                  dataSource={arAgingQuery.data?.partners ?? []}
                  locale={{ emptyText: 'Chưa có dữ liệu tuổi nợ phải thu.' }}
                  columns={[
                    { title: 'ID KH', dataIndex: 'partner_id', width: 90 },
                    { title: '0–30 ngày', dataIndex: 'bucket_0_30', align: 'right', render: (v: string) => formatVnd(v) },
                    { title: '31–60 ngày', dataIndex: 'bucket_31_60', align: 'right', render: (v: string) => formatVnd(v) },
                    { title: '61–90 ngày', dataIndex: 'bucket_61_90', align: 'right', render: (v: string) => formatVnd(v) },
                    { title: '> 90 ngày', dataIndex: 'bucket_over_90', align: 'right', render: (v: string) => formatVnd(v) },
                    { title: 'Chưa đối trừ', dataIndex: 'unapplied_credits', align: 'right', render: (v: string) => formatVnd(v) },
                    { title: 'Tổng nợ (đ)', dataIndex: 'net_balance', align: 'right', render: (v: string) => formatVnd(v) },
                  ]}
                />
                <Typography.Title level={5}>Tuổi nợ Phải trả (331)</Typography.Title>
                <Table<PartnerAgingRowDto>
                  rowKey="partner_id"
                  loading={apAgingQuery.isLoading}
                  pagination={false}
                  dataSource={apAgingQuery.data?.partners ?? []}
                  locale={{ emptyText: 'Chưa có dữ liệu tuổi nợ phải trả.' }}
                  columns={[
                    { title: 'ID NCC', dataIndex: 'partner_id', width: 90 },
                    { title: '0–30 ngày', dataIndex: 'bucket_0_30', align: 'right', render: (v: string) => formatVnd(v) },
                    { title: '31–60 ngày', dataIndex: 'bucket_31_60', align: 'right', render: (v: string) => formatVnd(v) },
                    { title: '61–90 ngày', dataIndex: 'bucket_61_90', align: 'right', render: (v: string) => formatVnd(v) },
                    { title: '> 90 ngày', dataIndex: 'bucket_over_90', align: 'right', render: (v: string) => formatVnd(v) },
                    { title: 'Chưa đối trừ', dataIndex: 'unapplied_credits', align: 'right', render: (v: string) => formatVnd(v) },
                    { title: 'Tổng nợ (đ)', dataIndex: 'net_balance', align: 'right', render: (v: string) => formatVnd(v) },
                  ]}
                />
              </Space>
            ),
          },
        ]}
      />
    </Card>
  );
}
