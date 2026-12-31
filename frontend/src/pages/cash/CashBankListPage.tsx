import { useState } from 'react';
import {
  Alert,
  Button,
  Card,
  Col,
  Input,
  Row,
  Select,
  Space,
  Statistic,
  Table,
  Tabs,
  Tag,
  Typography,
} from 'antd';
import { PlusOutlined, SwapOutlined } from '@ant-design/icons';
import { useQuery } from '@tanstack/react-query';
import { cashHubApi, type CashOverviewRowDto } from '../../api/client';
import { StatusBadge, type StatusKind } from '../../components/StatusBadge';
import { formatVnd, getErrorMessage } from '../reporting/format';
import { CashBookTab } from './CashBookTab';
import { CashDirectModal } from './CashDirectModal';
import { CashTransferModal } from './CashTransferModal';

export function CashBankListPage({
  onCreateNew,
  activePeriod = '',
}: {
  onCreateNew: () => void;
  activePeriod?: string;
}) {
  const [fromDate, setFromDate] = useState('');
  const [toDate, setToDate] = useState('');
  const [accountType, setAccountType] = useState<'ALL' | 'CASH' | 'BANK'>('ALL');
  const [directOpen, setDirectOpen] = useState(false);
  const [transferOpen, setTransferOpen] = useState(false);

  const overviewQuery = useQuery({
    queryKey: ['cash', 'overview', fromDate, toDate, accountType],
    queryFn: () =>
      cashHubApi.overview({
        from: fromDate || undefined,
        to: toDate || undefined,
        account_type: accountType,
      }),
    retry: false,
  });

  const ov = overviewQuery.data;

  return (
    <Card
      title={
        <Typography.Title level={4} style={{ margin: 0 }}>
          Quỹ Tiền mặt (111) &amp; Ngân hàng (112)
        </Typography.Title>
      }
      extra={
        <Space wrap>
          <Button icon={<PlusOutlined />} onClick={() => setDirectOpen(true)}>
            Thu / Chi trực tiếp
          </Button>
          <Button icon={<SwapOutlined />} onClick={() => setTransferOpen(true)}>
            Chuyển tiền nội bộ
          </Button>
          <Button type="primary" icon={<PlusOutlined />} onClick={onCreateNew}>
            Thu / Chi công nợ
          </Button>
        </Space>
      }
    >
      <Row gutter={[16, 12]} style={{ marginBottom: 16 }}>
        <Col xs={12} sm={6}>
          <Card size="small" style={{ height: '100%' }}>
            <Statistic
              title="Tồn quỹ Tiền mặt (111)"
              value={formatVnd(ov?.cash_balance ?? '0')}
              formatter={(v) => String(v)}
            />
          </Card>
        </Col>
        <Col xs={12} sm={6}>
          <Card size="small" style={{ height: '100%' }}>
            <Statistic
              title="Tiền gửi Ngân hàng (112)"
              value={formatVnd(ov?.bank_balance ?? '0')}
              formatter={(v) => String(v)}
            />
          </Card>
        </Col>
        <Col xs={12} sm={6}>
          <Card size="small" style={{ height: '100%' }}>
            <Statistic
              title="Tổng Thu (ngoài chuyển quỹ)"
              value={formatVnd(ov?.total_receipts ?? '0')}
              formatter={(v) => String(v)}
            />
          </Card>
        </Col>
        <Col xs={12} sm={6}>
          <Card size="small" style={{ height: '100%' }}>
            <Statistic
              title="Tổng Chi (ngoài chuyển quỹ)"
              value={formatVnd(ov?.total_payments ?? '0')}
              formatter={(v) => String(v)}
            />
          </Card>
        </Col>
      </Row>

      {overviewQuery.isError && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Không tải được dữ liệu quỹ/ngân hàng: ${getErrorMessage(overviewQuery.error)}`}
        />
      )}

      <Tabs
        items={[
          {
            key: 'list',
            label: 'Phát sinh Thu / Chi',
            children: (
              <Space direction="vertical" style={{ width: '100%' }} size="middle">
                <Space wrap>
                  <Input
                    type="date"
                    aria-label="Từ ngày"
                    value={fromDate}
                    onChange={(e) => setFromDate(e.target.value)}
                    style={{ width: 145 }}
                  />
                  <Input
                    type="date"
                    aria-label="Đến ngày"
                    value={toDate}
                    onChange={(e) => setToDate(e.target.value)}
                    style={{ width: 145 }}
                  />
                  <Select<'ALL' | 'CASH' | 'BANK'>
                    value={accountType}
                    onChange={setAccountType}
                    style={{ width: 175 }}
                    options={[
                      { value: 'ALL', label: 'Tất cả (111 & 112)' },
                      { value: 'CASH', label: 'Tiền mặt (111)' },
                      { value: 'BANK', label: 'Tiền gửi NH (112)' },
                    ]}
                  />
                </Space>
                <Table<CashOverviewRowDto>
                  rowKey="voucher_id"
                  size="small"
                  scroll={{ x: 'max-content' }}
                  loading={overviewQuery.isLoading}
                  dataSource={ov?.rows ?? []}
                  locale={{ emptyText: 'Chưa có phát sinh thu/chi.' }}
                  pagination={{ pageSize: 20 }}
                  columns={[
                    { title: 'Ngày CT', dataIndex: 'posting_date', width: 110 },
                    { title: 'Số CT', dataIndex: 'voucher_number', width: 140 },
                    {
                      title: 'Loại',
                      key: 'kind',
                      width: 120,
                      render: (_, r) =>
                        r.is_transfer ? (
                          <Tag color="blue">Chuyển quỹ</Tag>
                        ) : (
                          <Tag color="default">Thu / Chi</Tag>
                        ),
                    },
                    { title: 'Diễn giải', dataIndex: 'description' },
                    {
                      title: 'Thu (đ)',
                      dataIndex: 'receipt',
                      align: 'right',
                      render: (v: string) => formatVnd(v),
                    },
                    {
                      title: 'Chi (đ)',
                      dataIndex: 'payment',
                      align: 'right',
                      render: (v: string) => formatVnd(v),
                    },
                    {
                      title: 'Trạng thái',
                      dataIndex: 'status',
                      width: 110,
                      render: (s: string) => <StatusBadge status={s as StatusKind} />,
                    },
                  ]}
                />
              </Space>
            ),
          },
          {
            key: 'book',
            label: 'Sổ quỹ (S07-DN / S08-DN)',
            children: <CashBookTab defaultPeriod={activePeriod} />,
          },
        ]}
      />

      <CashDirectModal open={directOpen} onClose={() => setDirectOpen(false)} />
      <CashTransferModal open={transferOpen} onClose={() => setTransferOpen(false)} />
    </Card>
  );
}
