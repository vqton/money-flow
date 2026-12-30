import { useMemo, useState } from 'react';
import {
  Alert,
  Button,
  Card,
  Col,
  DatePicker,
  Form,
  Input,
  Radio,
  Row,
  Select,
  Space,
  Statistic,
  Table,
  Tabs,
  Tag,
  Typography,
  message,
} from 'antd';
import { DeleteOutlined, PlusOutlined } from '@ant-design/icons';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import dayjs from 'dayjs';
import {
  inventoryApi,
  mdmApi,
  setupApi,
  type InventoryVoucherResult,
  type InventoryVoucherType,
  type PeriodDto,
} from '../../api/client';
import {
  formatScaledDecimal,
  parseDecimalScaled,
  resolvePostingPeriodStatus,
} from '../gl/VoucherFormPage';

export interface InventoryFormPageProps {
  periods?: PeriodDto[];
  onCancel: () => void;
  onSaved: () => void;
}

export interface InventoryLineDraft {
  key: number;
  _rowKey?: string;
  item_id?: number;
  qty: string;
  unit_cost: string;
}

export function InventoryFormPage({ periods = [], onCancel }: InventoryFormPageProps) {
  const queryClient = useQueryClient();
  const [form] = Form.useForm();
  const [movementType, setMovementType] = useState<InventoryVoucherType>('TRANSFER');
  const [warehouseId, setWarehouseId] = useState<number | undefined>(undefined);
  const [toWarehouseId, setToWarehouseId] = useState<number | undefined>(undefined);
  const [counterpartAccount, setCounterpartAccount] = useState('642');
  const [movementDate, setMovementDate] = useState(() => new Date().toISOString().slice(0, 10));
  const [description, setDescription] = useState('Điều chuyển kho nội bộ');
  const [lines, setLines] = useState<InventoryLineDraft[]>([
    { key: 1, _rowKey: 'inv-line-1', qty: '1', unit_cost: '0' },
  ]);
  const [nextLineKey, setNextLineKey] = useState(2);
  const [idempotencyKey, setIdempotencyKey] = useState(
    () => `inv-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`,
  );
  const [postedResult, setPostedResult] = useState<InventoryVoucherResult | null>(null);

  const warehousesQuery = useQuery({
    queryKey: ['mdm', 'warehouses'],
    queryFn: mdmApi.listWarehouses,
    retry: false,
  });
  const itemsQuery = useQuery({
    queryKey: ['mdm', 'items'],
    queryFn: mdmApi.listItems,
    retry: false,
  });
  const balancesQuery = useQuery({
    queryKey: ['inventory', 'balances'],
    queryFn: () => inventoryApi.listBalances(),
    retry: false,
  });
  const accountsQuery = useQuery({
    queryKey: ['accounting', 'accounts'],
    queryFn: setupApi.listAccounts,
    retry: false,
  });

  const warehouses = warehousesQuery.data ?? [];
  const items = itemsQuery.data ?? [];
  const balances = balancesQuery.data ?? [];
  const detailAccounts = useMemo(
    () => (accountsQuery.data ?? []).filter((a) => a.is_active && a.is_detail),
    [accountsQuery.data],
  );
  const masterDataError =
    warehousesQuery.error ?? itemsQuery.error ?? balancesQuery.error ?? accountsQuery.error;

  const balanceByItemAtSource = useMemo(() => {
    const map = new Map<number, { qty: string; avgCost: string }>();
    if (!warehouseId) return map;
    for (const b of balances) {
      if (b.warehouse_id === warehouseId) {
        map.set(b.item_id, { qty: b.qty_on_hand, avgCost: b.avg_unit_cost });
      }
    }
    return map;
  }, [balances, warehouseId]);

  const periodStatus = resolvePostingPeriodStatus(movementDate, periods);
  const sameWarehouse =
    movementType === 'TRANSFER' &&
    warehouseId !== undefined &&
    toWarehouseId !== undefined &&
    warehouseId === toWarehouseId;

  const previewTotals = useMemo(() => {
    let totalQtyScaled = 0n;
    let totalValueScaled = 0n;
    for (const l of lines) {
      const q = parseDecimalScaled(l.qty);
      if (q === null || q <= 0n) continue;
      totalQtyScaled += q;
      const unitStr =
        movementType === 'RECEIPT'
          ? l.unit_cost
          : (l.item_id ? balanceByItemAtSource.get(l.item_id)?.avgCost : undefined) ?? '0';
      const u = parseDecimalScaled(unitStr);
      if (u !== null && u >= 0n) {
        totalValueScaled += (q * u) / 10_000n;
      }
    }
    return { totalQtyScaled, totalValueScaled };
  }, [lines, movementType, balanceByItemAtSource]);

  const createMutation = useMutation({
    mutationFn: () => {
      if (!warehouseId) {
        return Promise.reject(new Error('Vui lòng chọn kho'));
      }
      if (movementType === 'TRANSFER') {
        if (!toWarehouseId) {
          return Promise.reject(new Error('Vui lòng chọn kho nhận'));
        }
        if (sameWarehouse) {
          return Promise.reject(new Error('Kho xuất và kho nhận không được trùng nhau'));
        }
      }
      if (lines.some((l) => !l.item_id)) {
        return Promise.reject(new Error('Vui lòng chọn hàng hóa cho tất cả các dòng'));
      }
      for (const l of lines) {
        const q = parseDecimalScaled(l.qty);
        if (q === null || q <= 0n) {
          return Promise.reject(new Error('Số lượng mỗi dòng phải > 0'));
        }
      }
      return inventoryApi.postVoucher({
        movement_type: movementType,
        warehouse_id: warehouseId,
        ...(movementType === 'TRANSFER' ? { to_warehouse_id: toWarehouseId } : {}),
        ...(movementType !== 'TRANSFER' ? { counterpart_account_code: counterpartAccount } : {}),
        posting_date: movementDate,
        description: description.trim() || 'Phiếu kho',
        idempotency_key: idempotencyKey,
        lines: lines.map((l) => ({
          item_id: l.item_id as number,
          qty: l.qty.trim(),
          ...(movementType === 'RECEIPT' ? { unit_cost: l.unit_cost.trim() || '0' } : {}),
        })),
      });
    },
    onSuccess: async (res) => {
      setPostedResult(res);
      const nextKey = `inv-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`;
      setIdempotencyKey(nextKey);
      await queryClient.invalidateQueries({ queryKey: ['inventory', 'movements'] });
      await queryClient.invalidateQueries({ queryKey: ['inventory', 'balances'] });
      await queryClient.invalidateQueries({ queryKey: ['trading', 'reconciliation'] });
      void message.success(
        res.gl_impact
          ? `Đã ghi sổ phiếu kho ${res.voucher?.voucher_number ?? ''}`
          : 'Đã chuyển kho thành công (không phát sinh bút toán Sổ cái)',
      );
    },
    onError: (err: Error) => void message.error(err.message),
  });

  const tableRows = lines.map((l) => ({
    ...l,
    _rowKey: l._rowKey ?? `inv-line-${l.key}`,
  }));

  return (
    <Card
      title={
        <Space wrap>
          <Typography.Title level={4} style={{ margin: 0 }}>
            Lập Phiếu Kho Đa dòng (Nhập / Xuất / Chuyển kho)
          </Typography.Title>
          {periodStatus.state === 'OPEN' && (
            <Tag color="green">Kỳ {periodStatus.periodCode}: Đang mở</Tag>
          )}
          {periodStatus.state === 'CLOSED' && (
            <Tag color="red">Kỳ {periodStatus.periodCode}: Đã khóa</Tag>
          )}
        </Space>
      }
      extra={<Button onClick={onCancel}>Quay lại</Button>}
    >
      {movementType === 'TRANSFER' && (
        <Alert
          type="info"
          showIcon
          style={{ marginBottom: 16 }}
          message="Chuyển kho nội bộ chỉ điều chuyển số lượng & giá trị giữa các kho, không tạo bút toán Sổ cái (Zero GL impact)."
        />
      )}
      {masterDataError && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Không tải được danh mục kho/hàng hóa: ${(masterDataError as Error).message}`}
        />
      )}
      {periodStatus.state === 'CLOSED' && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Kỳ kế toán ${periodStatus.periodCode} đã khóa — máy chủ sẽ từ chối ghi sổ phiếu kho.`}
        />
      )}
      {periodStatus.state === 'UNMATCHED' && (
        <Alert
          type="warning"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Không có kỳ kế toán nào bao phủ ngày ${movementDate} — vui lòng tạo/mở kỳ trước khi ghi sổ.`}
        />
      )}
      {sameWarehouse && (
        <Alert
          type="warning"
          showIcon
          style={{ marginBottom: 16 }}
          message="Kho xuất và kho nhận không được giống nhau."
        />
      )}
      {createMutation.isError && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 16 }}
          message={(createMutation.error as Error).message}
        />
      )}
      {postedResult && (
        <Alert
          type="success"
          showIcon
          style={{ marginBottom: 16 }}
          message={
            postedResult.gl_impact
              ? `Đã ghi sổ ${postedResult.voucher?.voucher_number ?? ''} — SL: ${postedResult.total_qty}, Giá trị: ${postedResult.total_value} VND`
              : `Chuyển kho thành công — SL: ${postedResult.total_qty}, Giá trị chuyển: ${postedResult.total_value} VND (Zero GL impact)`
          }
        />
      )}

      <Form form={form} layout="vertical" onFinish={() => createMutation.mutate()}>
        <Row gutter={16}>
          <Col xs={24} md={12}>
            <Form.Item label="Loại phiếu kho">
              <Radio.Group
                value={movementType}
                onChange={(e) => {
                  const t = e.target.value as InventoryVoucherType;
                  setMovementType(t);
                  setIdempotencyKey(`inv-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`);
                  if (t === 'TRANSFER') setDescription('Điều chuyển kho nội bộ');
                  else if (t === 'RECEIPT') setDescription('Nhập kho nội bộ');
                  else setDescription('Xuất kho sử dụng nội bộ');
                }}
              >
                <Radio.Button value="RECEIPT">Nhập kho (RECEIPT)</Radio.Button>
                <Radio.Button value="ISSUE">Xuất kho (ISSUE)</Radio.Button>
                <Radio.Button value="TRANSFER">Chuyển kho (TRANSFER)</Radio.Button>
              </Radio.Group>
            </Form.Item>
          </Col>
          <Col xs={24} md={6}>
            <Form.Item label="Ngày hạch toán" required>
              <DatePicker
                style={{ width: '100%' }}
                value={dayjs(movementDate)}
                format="DD/MM/YYYY"
                allowClear={false}
                onChange={(d) => {
                  if (d) setMovementDate(d.format('YYYY-MM-DD'));
                }}
              />
            </Form.Item>
          </Col>
        </Row>

        <Row gutter={16}>
          <Col xs={24} md={8}>
            <Form.Item
              label={movementType === 'RECEIPT' ? 'Kho nhập' : 'Kho xuất'}
              required
            >
              <Select
                showSearch
                optionFilterProp="label"
                placeholder="Chọn kho..."
                value={warehouseId}
                onChange={(v) => setWarehouseId(v)}
                options={warehouses.map((w) => ({
                  value: w.id,
                  label: `${w.code} - ${w.name}`,
                }))}
              />
            </Form.Item>
          </Col>
          {movementType === 'TRANSFER' ? (
            <Col xs={24} md={8}>
              <Form.Item label="Kho nhận" required>
                <Select
                  showSearch
                  optionFilterProp="label"
                  placeholder="Chọn kho nhận..."
                  value={toWarehouseId}
                  onChange={(v) => setToWarehouseId(v)}
                  options={warehouses.map((w) => ({
                    value: w.id,
                    label: `${w.code} - ${w.name}`,
                  }))}
                />
              </Form.Item>
            </Col>
          ) : (
            <Col xs={24} md={8}>
              <Form.Item
                label={movementType === 'RECEIPT' ? 'TK Có đối ứng' : 'TK Nợ đối ứng'}
                required
              >
                <Select
                  showSearch
                  optionFilterProp="label"
                  value={counterpartAccount}
                  onChange={(v) => setCounterpartAccount(v)}
                  options={detailAccounts.map((a) => ({
                    value: a.account_code,
                    label: `${a.account_code} - ${a.name_vi}`,
                  }))}
                />
              </Form.Item>
            </Col>
          )}
          <Col xs={24} md={8}>
            <Form.Item label="Diễn giải">
              <Input value={description} onChange={(e) => setDescription(e.target.value)} />
            </Form.Item>
          </Col>
        </Row>

        <Tabs
          defaultActiveKey="lines"
          items={[
            {
              key: 'lines',
              label: '1. Chi tiết Vật tư / Hàng hóa',
              children: (
                <>
                  <Table
                    size="small"
                    pagination={false}
                    rowKey="_rowKey"
                    dataSource={tableRows}
                    scroll={{ x: 840 }}
                    columns={[
                      { title: '#', width: 44, render: (_v, _r, idx) => idx + 1 },
                      {
                        title: 'Hàng hóa (SKU)',
                        width: 260,
                        render: (_v, rec) => (
                          <Select
                            style={{ width: '100%' }}
                            showSearch
                            optionFilterProp="label"
                            placeholder="Chọn vật tư / hàng hóa..."
                            value={rec.item_id}
                            onChange={(val) =>
                              setLines((prev) =>
                                prev.map((l) => (l.key === rec.key ? { ...l, item_id: val } : l)),
                              )
                            }
                            options={items.map((it) => ({
                              value: it.id,
                              label: `${it.sku} - ${it.name} (${it.uom})`,
                            }))}
                          />
                        ),
                      },
                      {
                        title: 'Tồn tại kho',
                        width: 110,
                        align: 'right',
                        render: (_v, rec) =>
                          rec.item_id ? (balanceByItemAtSource.get(rec.item_id)?.qty ?? '0') : '—',
                      },
                      {
                        title: 'Số lượng',
                        width: 110,
                        render: (_v, rec) => (
                          <Input
                            value={rec.qty}
                            style={{ textAlign: 'right', fontVariantNumeric: 'tabular-nums' }}
                            onChange={(e) => {
                              const val = e.target.value;
                              setLines((prev) =>
                                prev.map((l) => (l.key === rec.key ? { ...l, qty: val } : l)),
                              );
                            }}
                          />
                        ),
                      },
                      {
                        title: movementType === 'RECEIPT' ? 'Đơn giá nhập' : 'Đơn giá BQ hiện tại',
                        width: 150,
                        render: (_v, rec) =>
                          movementType === 'RECEIPT' ? (
                            <Input
                              value={rec.unit_cost}
                              style={{ textAlign: 'right', fontVariantNumeric: 'tabular-nums' }}
                              onChange={(e) => {
                                const val = e.target.value;
                                setLines((prev) =>
                                  prev.map((l) =>
                                    l.key === rec.key ? { ...l, unit_cost: val } : l,
                                  ),
                                );
                              }}
                            />
                          ) : (
                            <Typography.Text type="secondary">
                              {rec.item_id
                                ? (balanceByItemAtSource.get(rec.item_id)?.avgCost ?? '0')
                                : '—'}
                            </Typography.Text>
                          ),
                      },
                      {
                        title: '',
                        width: 48,
                        render: (_v, rec) => (
                          <Button
                            type="text"
                            danger
                            icon={<DeleteOutlined />}
                            disabled={lines.length <= 1}
                            onClick={() =>
                              setLines((prev) => prev.filter((l) => l.key !== rec.key))
                            }
                          />
                        ),
                      },
                    ]}
                  />
                  <Button
                    type="dashed"
                    icon={<PlusOutlined />}
                    style={{ marginTop: 12 }}
                    onClick={() => {
                      const k = nextLineKey;
                      setNextLineKey((n) => n + 1);
                      setLines((prev) => [
                        ...prev,
                        { key: k, _rowKey: `inv-line-${k}`, qty: '1', unit_cost: '0' },
                      ]);
                    }}
                  >
                    Thêm dòng hàng hóa
                  </Button>
                </>
              ),
            },
            {
              key: 'meta',
              label: '2. Diễn giải & Tham chiếu',
              children: (
                <Row gutter={16}>
                  <Col xs={24} md={12}>
                    <Form.Item label="Mã chống trùng (Idempotency Key)">
                      <Input value={idempotencyKey} disabled />
                    </Form.Item>
                  </Col>
                </Row>
              ),
            },
          ]}
        />

        <Row
          gutter={16}
          style={{
            marginTop: 20,
            padding: 16,
            borderRadius: 8,
            background: '#f8fafc',
            border: '1px solid #e2e8f0',
          }}
        >
          <Col xs={24} md={8}>
            <Statistic
              title="Tổng số dòng"
              value={lines.length}
              formatter={(v) => String(v)}
            />
          </Col>
          <Col xs={24} md={8}>
            <Statistic
              title="Tổng số lượng"
              value={formatScaledDecimal(previewTotals.totalQtyScaled)}
              formatter={(v) => String(v)}
            />
          </Col>
          <Col xs={24} md={8}>
            <Statistic
              title="Tổng giá trị ước tính"
              value={formatScaledDecimal(previewTotals.totalValueScaled)}
              suffix="VND"
              formatter={(v) => String(v)}
            />
          </Col>
        </Row>

        <Space style={{ marginTop: 20 }}>
          <Button
            type="primary"
            htmlType="submit"
            loading={createMutation.isPending}
            disabled={periodStatus.state !== 'OPEN' || sameWarehouse}
          >
            Ghi sổ Phiếu Kho
          </Button>
          <Button onClick={onCancel}>Hủy</Button>
        </Space>
      </Form>
    </Card>
  );
}
