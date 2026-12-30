import { useMemo, useState } from 'react';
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
import { PlusOutlined } from '@ant-design/icons';
import { useQuery } from '@tanstack/react-query';
import {
  inventoryApi,
  mdmApi,
  type InventoryBalanceDto,
  type InventoryMovementSummaryDto,
} from '../../api/client';
import { StatusBadge, type StatusKind } from '../../components/StatusBadge';
import { formatScaledDecimal, parseDecimalScaled } from '../gl/VoucherFormPage';
import { formatVnd } from '../reporting/format';

export interface InventoryKpiScaled {
  totalBalanceValueScaled: bigint;
  totalReceiptValueScaled: bigint;
  totalIssueValueScaled: bigint;
  skuCount: number;
}

export function computeInventoryKpiScaled(
  balances: InventoryBalanceDto[],
  movements: InventoryMovementSummaryDto[],
): InventoryKpiScaled {
  let totalBalanceValueScaled = 0n;
  const skus = new Set<string>();
  for (const b of balances) {
    const q = parseDecimalScaled(b.qty_on_hand ?? '0') ?? 0n;
    if (q > 0n) skus.add(b.item_sku);
    totalBalanceValueScaled += parseDecimalScaled(b.total_value ?? '0') ?? 0n;
  }
  let totalReceiptValueScaled = 0n;
  let totalIssueValueScaled = 0n;
  for (const m of movements) {
    if (m.status !== 'POSTED') continue;
    const val = parseDecimalScaled(m.total_value ?? '0') ?? 0n;
    if (m.movement_type === 'RECEIPT') totalReceiptValueScaled += val;
    else if (m.movement_type === 'ISSUE') totalIssueValueScaled += val;
  }
  return {
    totalBalanceValueScaled,
    totalReceiptValueScaled,
    totalIssueValueScaled,
    skuCount: skus.size,
  };
}

export function InventoryListPage({ onCreateNew }: { onCreateNew: () => void }) {
  const [warehouseFilter, setWarehouseFilter] = useState<number | undefined>(undefined);
  const [typeFilter, setTypeFilter] = useState<string>('ALL');
  const [searchText, setSearchText] = useState('');

  const { data: movements = [], isLoading, error } = useQuery({
    queryKey: ['inventory', 'movements'],
    queryFn: inventoryApi.listMovements,
    retry: false,
  });
  const {
    data: balances = [],
    isLoading: balancesLoading,
    error: balancesError,
  } = useQuery({
    queryKey: ['inventory', 'balances'],
    queryFn: () => inventoryApi.listBalances(),
    retry: false,
  });
  const { data: warehouses = [], error: warehousesError } = useQuery({
    queryKey: ['mdm', 'warehouses'],
    queryFn: mdmApi.listWarehouses,
    retry: false,
  });

  const kpi = useMemo(
    () => computeInventoryKpiScaled(balances, movements),
    [balances, movements],
  );

  const queryLower = searchText.trim().toLowerCase();
  const filteredMovements = useMemo(
    () =>
      movements.filter((m) => {
        if (warehouseFilter !== undefined && m.warehouse_id !== warehouseFilter) return false;
        if (typeFilter !== 'ALL' && m.movement_type !== typeFilter) return false;
        if (queryLower) {
          const hay = `${m.voucher_number ?? ''} ${m.item_sku} ${m.item_name} ${m.warehouse_name}`.toLowerCase();
          if (!hay.includes(queryLower)) return false;
        }
        return true;
      }),
    [movements, warehouseFilter, typeFilter, queryLower],
  );

  const filteredBalances = useMemo(
    () =>
      balances.filter((b) => {
        if (warehouseFilter !== undefined && b.warehouse_id !== warehouseFilter) return false;
        if (queryLower) {
          const hay = `${b.item_sku} ${b.item_name} ${b.warehouse_name} ${b.warehouse_code}`.toLowerCase();
          if (!hay.includes(queryLower)) return false;
        }
        return true;
      }),
    [balances, warehouseFilter, queryLower],
  );

  const loadError = error ?? balancesError ?? warehousesError;

  return (
    <Card
      title={
        <Typography.Title level={4} style={{ margin: 0 }}>
          Kho: Nhật ký Nhập / Xuất / Chuyển &amp; Tồn kho tức thời
        </Typography.Title>
      }
      extra={
        <Button type="primary" icon={<PlusOutlined />} onClick={onCreateNew}>
          Lập Phiếu Kho
        </Button>
      }
    >
      {loadError && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Không tải được dữ liệu kho: ${(loadError as Error).message}`}
        />
      )}

      <Row
        gutter={16}
        style={{
          marginBottom: 16,
          padding: 14,
          borderRadius: 8,
          background: '#f8fafc',
          border: '1px solid #e2e8f0',
        }}
      >
        <Col xs={12} md={6}>
          <Statistic
            title="Tổng giá trị tồn kho"
            value={formatScaledDecimal(kpi.totalBalanceValueScaled)}
            suffix="đ"
            formatter={(v) => String(v)}
          />
        </Col>
        <Col xs={12} md={6}>
          <Statistic
            title="Tổng nhập kho (POSTED)"
            value={formatScaledDecimal(kpi.totalReceiptValueScaled)}
            suffix="đ"
            formatter={(v) => String(v)}
          />
        </Col>
        <Col xs={12} md={6}>
          <Statistic
            title="Tổng xuất kho (POSTED)"
            value={formatScaledDecimal(kpi.totalIssueValueScaled)}
            suffix="đ"
            formatter={(v) => String(v)}
          />
        </Col>
        <Col xs={12} md={6}>
          <Statistic
            title="Số SKU đang có tồn"
            value={kpi.skuCount}
            formatter={(v) => String(v)}
          />
        </Col>
      </Row>

      <Space wrap style={{ marginBottom: 16 }}>
        <Select
          allowClear
          style={{ width: 220 }}
          placeholder="Lọc theo Kho..."
          value={warehouseFilter}
          onChange={(v) => setWarehouseFilter(v)}
          options={warehouses.map((w) => ({
            value: w.id,
            label: `${w.code} - ${w.name}`,
          }))}
        />
        <Select
          style={{ width: 190 }}
          value={typeFilter}
          onChange={(v) => setTypeFilter(v)}
          options={[
            { value: 'ALL', label: 'Tất cả loại phiếu' },
            { value: 'RECEIPT', label: 'Nhập kho (RECEIPT)' },
            { value: 'ISSUE', label: 'Xuất kho (ISSUE)' },
            { value: 'TRANSFER_OUT', label: 'Xuất chuyển kho' },
            { value: 'TRANSFER_IN', label: 'Nhập chuyển kho' },
          ]}
        />
        <Input.Search
          allowClear
          style={{ width: 260 }}
          placeholder="Tìm số CT / SKU / tên hàng..."
          value={searchText}
          onChange={(e) => setSearchText(e.target.value)}
        />
      </Space>

      <Tabs
        defaultActiveKey="movements"
        items={[
          {
            key: 'movements',
            label: `1. Nhật ký Nhập / Xuất / Chuyển (${filteredMovements.length})`,
            children: (
              <Table<InventoryMovementSummaryDto>
                rowKey="id"
                loading={isLoading}
                dataSource={filteredMovements}
                size="middle"
                pagination={{ pageSize: 15 }}
                columns={[
                  { title: 'Ngày CT', dataIndex: 'movement_date', width: 115 },
                  {
                    title: 'Số chứng từ',
                    dataIndex: 'voucher_number',
                    width: 155,
                    render: (v: string | null) =>
                      v ? <Typography.Text strong>{v}</Typography.Text> : 'Chuyển kho (0 GL)',
                  },
                  {
                    title: 'Loại',
                    dataIndex: 'movement_type',
                    width: 130,
                    render: (t: string) => (
                      <Tag
                        color={
                          t === 'RECEIPT' || t === 'TRANSFER_IN'
                            ? 'green'
                            : t === 'ISSUE' || t === 'TRANSFER_OUT'
                              ? 'volcano'
                              : 'blue'
                        }
                      >
                        {t}
                      </Tag>
                    ),
                  },
                  { title: 'Kho', dataIndex: 'warehouse_name', width: 150 },
                  { title: 'SKU', dataIndex: 'item_sku', width: 110 },
                  { title: 'Tên hàng', dataIndex: 'item_name' },
                  { title: 'SL', dataIndex: 'qty', align: 'right', width: 90 },
                  {
                    title: 'Đơn giá',
                    dataIndex: 'unit_cost',
                    align: 'right',
                    width: 120,
                    render: (v: string) => formatVnd(v),
                  },
                  {
                    title: 'Thành tiền',
                    dataIndex: 'total_value',
                    align: 'right',
                    width: 135,
                    render: (v: string) => formatVnd(v),
                  },
                  {
                    title: 'Trạng thái',
                    dataIndex: 'status',
                    width: 115,
                    render: (s: string) => <StatusBadge status={s as StatusKind} />,
                  },
                ]}
              />
            ),
          },
          {
            key: 'balances',
            label: `2. Tồn kho tức thời (${filteredBalances.length})`,
            children: (
              <Table<InventoryBalanceDto>
                rowKey={(r) => `${r.warehouse_id}-${r.item_id}`}
                loading={balancesLoading}
                dataSource={filteredBalances}
                size="middle"
                pagination={{ pageSize: 15 }}
                columns={[
                  {
                    title: 'Kho',
                    width: 180,
                    render: (_v, r) => `${r.warehouse_code} - ${r.warehouse_name}`,
                  },
                  { title: 'SKU', dataIndex: 'item_sku', width: 120 },
                  { title: 'Tên hàng hóa', dataIndex: 'item_name' },
                  { title: 'ĐVT', dataIndex: 'uom', width: 80 },
                  {
                    title: 'SL Tồn',
                    dataIndex: 'qty_on_hand',
                    align: 'right',
                    width: 110,
                    render: (v: string) => <Typography.Text strong>{v}</Typography.Text>,
                  },
                  {
                    title: 'Đơn giá BQ',
                    dataIndex: 'avg_unit_cost',
                    align: 'right',
                    width: 135,
                    render: (v: string) => formatVnd(v),
                  },
                  {
                    title: 'Giá trị tồn kho',
                    dataIndex: 'total_value',
                    align: 'right',
                    width: 155,
                    render: (v: string) => <Typography.Text strong>{formatVnd(v)} đ</Typography.Text>,
                  },
                ]}
              />
            ),
          },
        ]}
      />
    </Card>
  );
}
