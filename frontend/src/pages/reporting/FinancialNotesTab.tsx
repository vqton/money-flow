import { useState } from 'react';
import { Alert, Button, Collapse, Descriptions, Space, Spin, Table, Tag, Typography } from 'antd';
import type { FinancialNotesDto, NoteAccountBalanceDto } from '../../api/client';
import { formatReportAmount, getErrorMessage } from './format';

const ALL_SECTION_KEYS = [
  'sec-company',
  'sec-v01',
  'sec-v04',
  'sec-v08',
  'sec-v17',
  'sec-v25',
  'sec-vi',
];

export interface FinancialNotesTabProps {
  formLabel: string;
  data?: FinancialNotesDto;
  isLoading: boolean;
  isError: boolean;
  error: unknown;
  negativeInParens: boolean;
}

export function FinancialNotesTab({
  formLabel,
  data,
  isLoading,
  isError,
  error,
  negativeInParens,
}: FinancialNotesTabProps) {
  const [activeKeys, setActiveKeys] = useState<string[]>(ALL_SECTION_KEYS);

  if (isError) {
    return (
      <Alert
        type="error"
        showIcon
        style={{ marginBottom: 16 }}
        message={`Không tải được ${formLabel}: ${getErrorMessage(error)}`}
      />
    );
  }
  if (isLoading) return <Spin />;
  if (!data) {
    return <Typography.Text type="secondary">Chưa có dữ liệu Thuyết minh BCTC.</Typography.Text>;
  }

  const accountColumns = [
    { title: 'TK', dataIndex: 'account_code', width: 90 },
    { title: 'Diễn giải', dataIndex: 'name_vi' },
    {
      title: 'Số dư (VND)',
      dataIndex: 'balance',
      width: 180,
      align: 'right' as const,
      render: (v: string) => (
        <span style={{ fontVariantNumeric: 'tabular-nums' }}>
          {formatReportAmount(v, negativeInParens)}
        </span>
      ),
    },
  ];

  const renderAccountTable = (rows: NoteAccountBalanceDto[], emptyText: string) => (
    <Table<NoteAccountBalanceDto>
      rowKey="account_code"
      size="small"
      pagination={false}
      dataSource={rows}
      locale={{ emptyText }}
      columns={accountColumns}
    />
  );

  const openSection = (key: string) => {
    setActiveKeys((prev) => (prev.includes(key) ? prev : [...prev, key]));
  };

  return (
    <Space direction="vertical" style={{ width: '100%' }} size="middle">
      <Space wrap style={{ justifyContent: 'space-between', width: '100%' }}>
        <Space wrap size="small">
          <Typography.Text strong>Mục lục nhanh:</Typography.Text>
          {[
            ['sec-company', 'I & II. Đặc điểm DN'],
            ['sec-v01', 'V.01 Tiền'],
            ['sec-v04', 'V.04 Kho'],
            ['sec-v08', 'V.08 TSCĐ'],
            ['sec-v17', 'V.17 Thuế'],
            ['sec-v25', 'V.25 Vốn CSH'],
            ['sec-vi', 'VI. KQHĐKD'],
          ].map(([key, label]) => (
            <Button key={key} size="small" onClick={() => openSection(key)}>
              {label}
            </Button>
          ))}
        </Space>
        <Button
          size="small"
          onClick={() =>
            setActiveKeys(activeKeys.length === ALL_SECTION_KEYS.length ? [] : ALL_SECTION_KEYS)
          }
        >
          {activeKeys.length === ALL_SECTION_KEYS.length ? 'Thu gọn tất cả' : 'Mở rộng tất cả'}
        </Button>
      </Space>

      <Collapse
        activeKey={activeKeys}
        onChange={(keys) => setActiveKeys(Array.isArray(keys) ? keys : [keys])}
        items={[
          {
            key: 'sec-company',
            label: `Phần I & II. Đặc điểm Doanh nghiệp & Chính sách Kế toán (${formLabel})`,
            children: data.company ? (
              <Descriptions bordered size="small" column={2}>
                <Descriptions.Item label="Tên doanh nghiệp">{data.company.legal_name}</Descriptions.Item>
                <Descriptions.Item label="Mã số thuế">{data.company.company_id}</Descriptions.Item>
                <Descriptions.Item label="Chế độ kế toán">
                  <Tag color="blue">{data.company.regime_code}</Tag>
                </Descriptions.Item>
                <Descriptions.Item label="Năm tài chính">
                  Bắt đầu tháng {data.company.fiscal_year_start_month} · ĐVT: {data.company.functional_currency}
                </Descriptions.Item>
              </Descriptions>
            ) : (
              <Typography.Text type="secondary">Chưa có thông tin doanh nghiệp.</Typography.Text>
            ),
          },
          {
            key: 'sec-v01',
            label: 'V.01 Tiền và các khoản tương đương tiền',
            children: renderAccountTable(data.cash_breakdown, 'Không có số dư tiền.'),
          },
          {
            key: 'sec-v04',
            label: 'V.04 Hàng tồn kho',
            children: (
              <Table
                rowKey="sku"
                size="small"
                pagination={false}
                dataSource={data.inventory_summary}
                locale={{ emptyText: 'Không có tồn kho cuối kỳ.' }}
                columns={[
                  { title: 'Mã VT', dataIndex: 'sku', width: 120 },
                  { title: 'Tên vật tư / hàng hóa', dataIndex: 'name' },
                  { title: 'SL tồn', dataIndex: 'qty_on_hand', width: 120, align: 'right' as const },
                  {
                    title: 'Giá trị tồn (VND)',
                    dataIndex: 'total_value',
                    width: 180,
                    align: 'right' as const,
                    render: (v: string) => formatReportAmount(v, negativeInParens),
                  },
                ]}
              />
            ),
          },
          {
            key: 'sec-v08',
            label: 'V.08 Tài sản cố định',
            children: renderAccountTable(data.fixed_assets, 'Không có tài sản cố định.'),
          },
          {
            key: 'sec-v17',
            label: 'V.17 Thuế và các khoản phải nộp Nhà nước',
            children: renderAccountTable(data.taxes, 'Không có số dư thuế.'),
          },
          {
            key: 'sec-v25',
            label: 'V.25 Vốn chủ sở hữu',
            children: renderAccountTable(data.equity, 'Không có số dư vốn chủ sở hữu.'),
          },
          {
            key: 'sec-vi',
            label: `Phần VI. Chi tiết Kết quả hoạt động kinh doanh (${data.period_code})`,
            children: (
              <Descriptions bordered size="small" column={2}>
                <Descriptions.Item label="Doanh thu thuần (511)">
                  {formatReportAmount(data.pnl_breakdown.revenue, negativeInParens)} đ
                </Descriptions.Item>
                <Descriptions.Item label="Giá vốn hàng bán (632)">
                  {formatReportAmount(data.pnl_breakdown.cogs, negativeInParens)} đ
                </Descriptions.Item>
                <Descriptions.Item label="Lợi nhuận gộp">
                  {formatReportAmount(data.pnl_breakdown.gross_profit, negativeInParens)} đ
                </Descriptions.Item>
                <Descriptions.Item label="Chi phí hoạt động (641/642)">
                  {formatReportAmount(data.pnl_breakdown.operating_expenses, negativeInParens)} đ
                </Descriptions.Item>
                <Descriptions.Item label="Lợi nhuận sau thuế TNDN" span={2}>
                  <Typography.Text strong>
                    {formatReportAmount(data.pnl_breakdown.net_profit, negativeInParens)} đ
                  </Typography.Text>
                </Descriptions.Item>
              </Descriptions>
            ),
          },
        ]}
      />
    </Space>
  );
}
