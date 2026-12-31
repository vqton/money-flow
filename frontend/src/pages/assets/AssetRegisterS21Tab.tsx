import { useMemo, useState } from 'react';
import { Button, Select, Space, Table, Tag, Typography } from 'antd';
import { PrinterOutlined } from '@ant-design/icons';
import type { FixedAssetDisposalDto, FixedAssetDto } from '../../api/client';
import { formatVnd } from '../reporting/format';

interface S21Row {
  id: number;
  code: string;
  name: string;
  asset_account: string;
  start_date: string;
  original_cost: string;
  useful_life_months: number;
  accumulated_depreciation: string;
  remaining_nbv: string;
  disposal_date: string | null;
  disposal_reason: string | null;
}

export function AssetRegisterS21Tab({
  assets,
  disposals,
}: {
  assets: FixedAssetDto[];
  disposals: FixedAssetDisposalDto[];
}) {
  const years = useMemo(() => {
    const set = new Set<string>();
    for (const a of assets) {
      if (a.start_date?.length >= 4) set.add(a.start_date.slice(0, 4));
    }
    if (set.size === 0) set.add(String(new Date().getFullYear()));
    return Array.from(set).sort().reverse();
  }, [assets]);

  const [fiscalYear, setFiscalYear] = useState<string>('');

  const rows: S21Row[] = useMemo(() => {
    const disposalByAsset = new Map<number, FixedAssetDisposalDto>();
    for (const d of disposals) {
      disposalByAsset.set(d.asset_id, d);
    }
    return assets
      .filter((a) => !fiscalYear || a.start_date.slice(0, 4) <= fiscalYear)
      .map((a) => {
        const d = disposalByAsset.get(a.id);
        return {
          id: a.id,
          code: a.code,
          name: a.name,
          asset_account: a.asset_account,
          start_date: a.start_date,
          original_cost: a.original_cost,
          useful_life_months: a.useful_life_months,
          accumulated_depreciation: a.accumulated_depreciation,
          remaining_nbv: a.remaining_nbv,
          disposal_date: d?.disposal_date ?? null,
          disposal_reason: d?.reason ?? null,
        };
      });
  }, [assets, disposals, fiscalYear]);

  return (
    <Space direction="vertical" style={{ width: '100%' }} size="middle">
      <Space wrap style={{ width: '100%', justifyContent: 'space-between' }}>
        <Space wrap>
          <Typography.Text strong>Sổ Tài sản cố định (Mẫu S21-DN)</Typography.Text>
          <Select
            allowClear
            placeholder="Tất cả các năm"
            value={fiscalYear || undefined}
            onChange={(v) => setFiscalYear(v ?? '')}
            style={{ width: 150 }}
            options={years.map((y) => ({ value: y, label: `Năm ${y}` }))}
          />
        </Space>
        <Button icon={<PrinterOutlined />} onClick={() => window.print()}>
          In Sổ S21-DN
        </Button>
      </Space>

      <Table<S21Row>
        rowKey="id"
        size="small"
        scroll={{ x: 'max-content' }}
        pagination={false}
        dataSource={rows}
        locale={{ emptyText: 'Chưa có tài sản cố định trong kỳ sổ.' }}
        columns={[
          { title: 'Mã TS', dataIndex: 'code', width: 100 },
          { title: 'Tên, nhãn hiệu TSCĐ', dataIndex: 'name' },
          { title: 'TK', dataIndex: 'asset_account', width: 70 },
          { title: 'Ngày ghi tăng', dataIndex: 'start_date', width: 110 },
          {
            title: 'Nguyên giá',
            dataIndex: 'original_cost',
            align: 'right',
            render: (v: string) => formatVnd(v),
          },
          {
            title: 'Số tháng KH',
            dataIndex: 'useful_life_months',
            width: 95,
            align: 'right',
          },
          {
            title: 'Hao mòn lũy kế',
            dataIndex: 'accumulated_depreciation',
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
            title: 'Ghi giảm TSCĐ',
            key: 'disposal',
            render: (_, r) =>
              r.disposal_date ? (
                <Tag color="red">
                  {r.disposal_date} — {r.disposal_reason}
                </Tag>
              ) : (
                <Tag color="green">Đang theo dõi</Tag>
              ),
          },
        ]}
      />
    </Space>
  );
}
