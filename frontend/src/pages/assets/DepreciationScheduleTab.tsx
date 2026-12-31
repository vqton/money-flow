import { useMemo, useState } from 'react';
import { Alert, Button, Select, Space, Table, Tag, Typography } from 'antd';
import { useQuery } from '@tanstack/react-query';
import {
  assetsApi,
  type DepreciationScheduleLineDto,
  type PeriodDto,
} from '../../api/client';
import { addDecimalStrings, formatVnd, getErrorMessage } from '../reporting/format';

export function DepreciationScheduleTab({
  defaultPeriod,
  periods,
  periodsError,
  onRunDepreciation,
  isRunning,
}: {
  defaultPeriod: string;
  periods: PeriodDto[];
  periodsError?: unknown;
  onRunDepreciation: () => void;
  isRunning: boolean;
}) {
  const [selectedPeriod, setSelectedPeriod] = useState<string>(defaultPeriod);

  const scheduleQuery = useQuery({
    queryKey: ['assets', 'depreciation-schedule', selectedPeriod || 'all'],
    queryFn: () => assetsApi.getDepreciationSchedule(selectedPeriod || undefined),
  });

  const rows = Array.isArray(scheduleQuery.data) ? scheduleQuery.data : [];

  const totalPeriodCharge = useMemo(() => {
    let sum = '0';
    for (const row of rows) {
      sum = addDecimalStrings(sum, row.depreciation_amount);
    }
    return sum;
  }, [rows]);

  const matchedPeriod = periods.find((p) => p.period_code === defaultPeriod);
  const isClosed = Boolean(matchedPeriod?.is_closed);

  return (
    <Space direction="vertical" style={{ width: '100%' }} size="middle">
      <Space wrap style={{ width: '100%', justifyContent: 'space-between' }}>
        <Space wrap>
          <Typography.Text>Kỳ tính khấu hao:</Typography.Text>
          <Select
            allowClear
            placeholder="Tất cả các kỳ"
            value={selectedPeriod || undefined}
            onChange={(val) => setSelectedPeriod(val ?? '')}
            style={{ width: 180 }}
            options={periods.map((p) => ({
              value: p.period_code,
              label: `${p.period_code}${p.is_closed ? ' (Đã khóa)' : ''}`,
            }))}
          />
          {rows.length > 0 && (
            <Tag color="blue">Tổng KH kỳ: {formatVnd(totalPeriodCharge)} đ</Tag>
          )}
        </Space>

        <Button
          type="primary"
          disabled={!defaultPeriod || isClosed}
          loading={isRunning}
          onClick={onRunDepreciation}
        >
          Chạy khấu hao kỳ {defaultPeriod || '...'}
        </Button>
      </Space>

      {periodsError ? (
        <Alert type="error" showIcon message={getErrorMessage(periodsError)} />
      ) : null}

      {isClosed && (
        <Alert
          type="warning"
          showIcon
          message={`Kỳ ${defaultPeriod} đã khóa sổ — chỉ xem bảng tính khấu hao.`}
        />
      )}

      {scheduleQuery.isError && (
        <Alert type="error" showIcon message={getErrorMessage(scheduleQuery.error)} />
      )}

      <Table<DepreciationScheduleLineDto>
        rowKey="id"
        size="small"
        scroll={{ x: 'max-content' }}
        loading={scheduleQuery.isLoading}
        dataSource={rows}
        locale={{ emptyText: 'Chưa có dữ liệu bảng tính khấu hao cho kỳ đã chọn.' }}
        columns={[
          { title: 'Kỳ', dataIndex: 'period_code', width: 90 },
          { title: 'Mã TS', dataIndex: 'asset_code', width: 105 },
          { title: 'Tên tài sản', dataIndex: 'asset_name' },
          { title: 'TK CP', dataIndex: 'expense_account', width: 75 },
          {
            title: 'Nguyên giá',
            dataIndex: 'original_cost',
            align: 'right',
            render: (v: string) => formatVnd(v),
          },
          {
            title: 'Hao mòn đầu kỳ',
            dataIndex: 'opening_accumulated',
            align: 'right',
            render: (v: string) => formatVnd(v),
          },
          {
            title: 'Khấu hao kỳ này',
            dataIndex: 'depreciation_amount',
            align: 'right',
            render: (v: string) => <Typography.Text strong>{formatVnd(v)}</Typography.Text>,
          },
          {
            title: 'Hao mòn cuối kỳ',
            dataIndex: 'closing_accumulated',
            align: 'right',
            render: (v: string) => formatVnd(v),
          },
          {
            title: 'Giá trị còn lại',
            dataIndex: 'remaining_nbv',
            align: 'right',
            render: (v: string) => formatVnd(v),
          },
          {
            title: 'Chứng từ',
            dataIndex: 'voucher_number',
            width: 115,
            render: (v: string | null, row) => v ?? (row.voucher_id ? `#${row.voucher_id}` : '—'),
          },
        ]}
      />
    </Space>
  );
}
