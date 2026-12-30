import { useEffect, useMemo, useState } from 'react';
import {
  Alert,
  Button,
  Card,
  Col,
  DatePicker,
  Input,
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
import dayjs from 'dayjs';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import {
  type OpeningArApItemInput,
  type OpeningBalanceRowInput,
  type OpeningInventoryItemInput,
  authApi,
  mdmApi,
  setupApi,
} from '../../api/client';
import {
  computeFxVndString,
  formatScaled4,
  isControlOpeningAccount,
  isValidDecimalInput,
  parseScaled4,
} from '../../utils/decimalMoney';

interface GlGridRow extends OpeningBalanceRowInput {
  _rowKey: string;
}

interface ArApGridRow extends OpeningArApItemInput {
  _rowKey: string;
}

interface InvGridRow extends OpeningInventoryItemInput {
  _rowKey: string;
}

function resolveArApVnd(item: OpeningArApItemInput): { debit: bigint; credit: bigint } {
  const dr = parseScaled4(item.debit);
  const cr = parseScaled4(item.credit);
  if (dr === 0n && cr === 0n && item.foreign_amount && parseScaled4(item.foreign_amount) > 0n) {
    const vnd = parseScaled4(computeFxVndString(item.foreign_amount, item.exchange_rate));
    return item.partner_type === 'CUSTOMER' ? { debit: vnd, credit: 0n } : { debit: 0n, credit: vnd };
  }
  return { debit: dr, credit: cr };
}

/** Zero-float scaled BigInt equilibrium check across GL + AR/AP + Inventory cutover tabs. */
export function isOpeningBalanced(
  rows: OpeningBalanceRowInput[],
  arApItems: OpeningArApItemInput[],
  inventoryItems: OpeningInventoryItemInput[],
): boolean {
  let totalDr = 0n;
  let totalCr = 0n;
  for (const r of rows) {
    totalDr += parseScaled4(r.debit);
    totalCr += parseScaled4(r.credit);
  }
  for (const a of arApItems) {
    const { debit, credit } = resolveArApVnd(a);
    totalDr += debit;
    totalCr += credit;
  }
  for (const inv of inventoryItems) {
    totalDr += parseScaled4(inv.total_value);
  }
  return totalDr > 0n && totalDr === totalCr;
}

function newIdemKey(): string {
  return `OPEN-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`;
}

export function OpeningBalancesPage() {
  const queryClient = useQueryClient();
  const [postingDate, setPostingDate] = useState<string>('');
  const [idempotencyKey, setIdempotencyKey] = useState<string>(newIdemKey);
  const [glRows, setGlRows] = useState<GlGridRow[]>([]);
  const [arApRows, setArApRows] = useState<ArApGridRow[]>([]);
  const [invRows, setInvRows] = useState<InvGridRow[]>([]);
  const [hydrated, setHydrated] = useState(false);

  const meQuery = useQuery({
    queryKey: ['auth', 'me'],
    queryFn: authApi.me,
    retry: false,
  });
  const canEdit = meQuery.data?.role === 'ADMIN' || meQuery.data?.role === 'CHIEF_ACCOUNTANT';

  const snapshotQuery = useQuery({
    queryKey: ['accounting', 'opening-balances'],
    queryFn: setupApi.getOpeningBalances,
    retry: false,
  });

  const periodsQuery = useQuery({
    queryKey: ['accounting', 'periods'],
    queryFn: setupApi.listPeriods,
    retry: false,
  });

  const accountsQuery = useQuery({
    queryKey: ['accounting', 'accounts'],
    queryFn: setupApi.listAccounts,
    retry: false,
  });

  const customersQuery = useQuery({
    queryKey: ['mdm', 'customers'],
    queryFn: mdmApi.listCustomers,
    retry: false,
  });

  const suppliersQuery = useQuery({
    queryKey: ['mdm', 'suppliers'],
    queryFn: mdmApi.listSuppliers,
    retry: false,
  });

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

  useEffect(() => {
    if (!snapshotQuery.data) {
      setHydrated(false);
      return;
    }
    if (hydrated) return;
    const snap = snapshotQuery.data;
    if (snap.posting_date) {
      setPostingDate(snap.posting_date);
    } else if (periodsQuery.data && periodsQuery.data.length > 0) {
      const firstOpen = periodsQuery.data.find((p) => !p.is_closed) ?? periodsQuery.data[0];
      setPostingDate(firstOpen.start_date);
    }
    setGlRows(
      snap.rows
        .filter((r) => !isControlOpeningAccount(r.code))
        .map((r, i) => ({ ...r, _rowKey: `gl-${i}-${r.code}` })),
    );
    setArApRows(
      snap.ar_ap_items.map((a, i) => ({ ...a, _rowKey: `arap-${i}-${a.partner_id}` })),
    );
    setInvRows(
      snap.inventory_items.map((inv, i) => ({
        ...inv,
        _rowKey: `inv-${i}-${inv.warehouse_id}-${inv.item_id}`,
      })),
    );
    setHydrated(true);
  }, [hydrated, snapshotQuery.data, periodsQuery.data]);

  // Date-aware period lock check
  const matchedPeriod = useMemo(() => {
    if (!postingDate || !periodsQuery.data) return undefined;
    return periodsQuery.data.find(
      (p) => p.start_date <= postingDate && postingDate <= p.end_date,
    );
  }, [postingDate, periodsQuery.data]);
  const isPeriodClosed = Boolean(matchedPeriod?.is_closed);

  // Totals in scaled BigInt (10^4)
  const { totalDebit, totalCredit, diff } = useMemo(() => {
    let dr = 0n;
    let cr = 0n;
    for (const r of glRows) {
      dr += parseScaled4(r.debit);
      cr += parseScaled4(r.credit);
    }
    for (const a of arApRows) {
      const res = resolveArApVnd(a);
      dr += res.debit;
      cr += res.credit;
    }
    for (const inv of invRows) {
      dr += parseScaled4(inv.total_value);
    }
    return { totalDebit: dr, totalCredit: cr, diff: dr - cr };
  }, [glRows, arApRows, invRows]);

  const isBalanced = totalDebit > 0n && diff === 0n;

  const saveMutation = useMutation({
    mutationFn: () =>
      setupApi.saveOpeningBalances({
        posting_date: postingDate || null,
        idempotency_key: idempotencyKey,
        rows: glRows.map(({ code, debit, credit }) => ({ code, debit, credit })),
        ar_ap_items: arApRows.map(({ _rowKey: _, ...rest }) => rest),
        inventory_items: invRows.map(({ _rowKey: _, ...rest }) => rest),
      }),
    onSuccess: (res) => {
      void message.success(
        res.replayed
          ? `Đã phát lại kết chuyển đầu kỳ (${res.voucher_number})`
          : `Đã ghi sổ số dư đầu kỳ (${res.voucher_number})`,
      );
      setIdempotencyKey(newIdemKey());
      void queryClient.invalidateQueries({ queryKey: ['accounting', 'opening-balances'] });
    },
    onError: (err: Error) => void message.error(err.message),
  });

  const nonControlAccounts = useMemo(
    () =>
      (accountsQuery.data ?? []).filter(
        (a) => a.is_active && a.is_detail && !isControlOpeningAccount(a.account_code),
      ),
    [accountsQuery.data],
  );

  const debtAccounts = useMemo(
    () =>
      (accountsQuery.data ?? []).filter(
        (a) =>
          a.is_active &&
          a.is_detail &&
          (a.account_code.startsWith('131') || a.account_code.startsWith('331')),
      ),
    [accountsQuery.data],
  );

  const invAccounts = useMemo(
    () =>
      (accountsQuery.data ?? []).filter(
        (a) =>
          a.is_active &&
          a.is_detail &&
          isControlOpeningAccount(a.account_code) &&
          !a.account_code.startsWith('131') &&
          !a.account_code.startsWith('331'),
      ),
    [accountsQuery.data],
  );

  const queryError =
    snapshotQuery.error ??
    periodsQuery.error ??
    accountsQuery.error ??
    customersQuery.error ??
    suppliersQuery.error ??
    warehousesQuery.error ??
    itemsQuery.error;

  return (
    <Card
      styles={{
        header: { flexWrap: 'wrap', gap: 8 },
        title: { flex: '1 1 auto', overflow: 'visible', whiteSpace: 'normal' },
      }}
      title={
        <Space wrap>
          <Typography.Title level={4} style={{ margin: 0 }}>
            Số dư Đầu kỳ
          </Typography.Title>
          {snapshotQuery.data?.voucher_id && (
            <Tag color="green">Đã kết chuyển (#{snapshotQuery.data.voucher_id})</Tag>
          )}
          {isPeriodClosed && <Tag color="red">Kỳ đã khóa</Tag>}
        </Space>
      }
      extra={
        <Space wrap>
          <DatePicker
            value={postingDate ? dayjs(postingDate) : null}
            onChange={(d) => setPostingDate(d ? d.format('YYYY-MM-DD') : '')}
            placeholder="Ngày kết chuyển"
          />
          <Button
            type="primary"
            disabled={!canEdit || !isBalanced || isPeriodClosed}
            loading={saveMutation.isPending}
            onClick={() => saveMutation.mutate()}
          >
            Lưu &amp; Ghi sổ đầu kỳ
          </Button>
        </Space>
      }
    >
      {queryError && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Lỗi tải dữ liệu đầu kỳ: ${(queryError as Error).message}`}
        />
      )}

      {isPeriodClosed && (
        <Alert
          type="warning"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Ngày kết chuyển ${postingDate} thuộc kỳ đã khóa (${matchedPeriod?.period_code}). Không thể ghi đè số dư đầu kỳ.`}
        />
      )}

      <Row gutter={[16, 16]} style={{ marginBottom: 16 }}>
        <Col xs={24} sm={8}>
          <Statistic
            title="Tổng Nợ (GL + Công nợ + Kho)"
            value={formatScaled4(totalDebit)}
            suffix="đ"
            formatter={(v) => String(v)}
          />
        </Col>
        <Col xs={24} sm={8}>
          <Statistic
            title="Tổng Có (GL + Công nợ)"
            value={formatScaled4(totalCredit)}
            suffix="đ"
            formatter={(v) => String(v)}
          />
        </Col>
        <Col xs={24} sm={8}>
          <Statistic
            title="Chênh lệch (Nợ - Có)"
            value={formatScaled4(diff)}
            suffix="đ"
            valueStyle={{ color: isBalanced ? '#16a34a' : '#dc2626' }}
            formatter={(v) => String(v)}
          />
        </Col>
      </Row>

      <Tabs
        defaultActiveKey="gl"
        items={[
          {
            key: 'gl',
            label: `1. TK Tổng hợp (${glRows.length})`,
            children: (
              <Space direction="vertical" style={{ width: '100%' }}>
                <Alert
                  type="info"
                  showIcon
                  message="Tài khoản công nợ (131/331) và tồn kho (151–153, 155–158) nhập ở Tab 2 & Tab 3 để tự động tổng hợp lên Sổ cái."
                />
                <Button
                  onClick={() =>
                    setGlRows((prev) => [
                      ...prev,
                      {
                        _rowKey: `gl-${Date.now()}-${prev.length}`,
                        code: nonControlAccounts[0]?.account_code ?? '1111',
                        debit: '0',
                        credit: '0',
                      },
                    ])
                  }
                >
                  + Thêm dòng tài khoản
                </Button>
                <Table<GlGridRow>
                  rowKey="_rowKey"
                  size="small"
                  pagination={false}
                  loading={snapshotQuery.isLoading}
                  dataSource={glRows}
                  columns={[
                    {
                      title: 'Tài khoản',
                      dataIndex: 'code',
                      width: 280,
                      render: (val: string, r) => (
                        <Select
                          showSearch
                          style={{ width: '100%' }}
                          value={val}
                          options={nonControlAccounts.map((a) => ({
                            label: `${a.account_code} — ${a.name_vi}`,
                            value: a.account_code,
                          }))}
                          onChange={(next) =>
                            setGlRows((prev) =>
                              prev.map((x) => (x._rowKey === r._rowKey ? { ...x, code: next } : x)),
                            )
                          }
                        />
                      ),
                    },
                    {
                      title: 'Dư Nợ (VND)',
                      dataIndex: 'debit',
                      render: (val: string, r) => (
                        <Input
                          value={val}
                          onChange={(e) => {
                            if (isValidDecimalInput(e.target.value)) {
                              const v = e.target.value || '0';
                              setGlRows((prev) =>
                                prev.map((x) =>
                                  x._rowKey === r._rowKey ? { ...x, debit: v, credit: '0' } : x,
                                ),
                              );
                            }
                          }}
                        />
                      ),
                    },
                    {
                      title: 'Dư Có (VND)',
                      dataIndex: 'credit',
                      render: (val: string, r) => (
                        <Input
                          value={val}
                          onChange={(e) => {
                            if (isValidDecimalInput(e.target.value)) {
                              const v = e.target.value || '0';
                              setGlRows((prev) =>
                                prev.map((x) =>
                                  x._rowKey === r._rowKey ? { ...x, credit: v, debit: '0' } : x,
                                ),
                              );
                            }
                          }}
                        />
                      ),
                    },
                    {
                      title: '',
                      width: 70,
                      render: (_, r) => (
                        <Button
                          size="small"
                          danger
                          type="link"
                          onClick={() =>
                            setGlRows((prev) => prev.filter((x) => x._rowKey !== r._rowKey))
                          }
                        >
                          Xóa
                        </Button>
                      ),
                    },
                  ]}
                />
              </Space>
            ),
          },
          {
            key: 'arap',
            label: `2. Công nợ đầu kỳ (${arApRows.length})`,
            children: (
              <Space direction="vertical" style={{ width: '100%' }}>
                <Button
                  onClick={() =>
                    setArApRows((prev) => [
                      ...prev,
                      {
                        _rowKey: `arap-${Date.now()}-${prev.length}`,
                        partner_type: 'CUSTOMER',
                        partner_id: customersQuery.data?.[0]?.id ?? 0,
                        account_code: '131',
                        reference_no: '',
                        currency_code: 'VND',
                        exchange_rate: '1',
                        foreign_amount: null,
                        debit: '0',
                        credit: '0',
                      },
                    ])
                  }
                >
                  + Thêm công nợ đối tượng
                </Button>
                <Table<ArApGridRow>
                  rowKey="_rowKey"
                  size="small"
                  pagination={false}
                  scroll={{ x: 1050 }}
                  dataSource={arApRows}
                  columns={[
                    {
                      title: 'Loại',
                      dataIndex: 'partner_type',
                      width: 130,
                      render: (val: 'CUSTOMER' | 'SUPPLIER', r) => (
                        <Select
                          value={val}
                          style={{ width: '100%' }}
                          options={[
                            { label: 'Khách hàng (131)', value: 'CUSTOMER' },
                            { label: 'Nhà cung cấp (331)', value: 'SUPPLIER' },
                          ]}
                          onChange={(next) =>
                            setArApRows((prev) =>
                              prev.map((x) => {
                                if (x._rowKey !== r._rowKey) return x;
                                const hasFx =
                                  x.currency_code !== 'VND' &&
                                  x.foreign_amount &&
                                  parseScaled4(x.foreign_amount) > 0n;
                                const vnd = hasFx
                                  ? computeFxVndString(x.foreign_amount!, x.exchange_rate)
                                  : null;
                                return {
                                  ...x,
                                  partner_type: next,
                                  account_code: next === 'CUSTOMER' ? '131' : '331',
                                  partner_id:
                                    next === 'CUSTOMER'
                                      ? (customersQuery.data?.[0]?.id ?? 0)
                                      : (suppliersQuery.data?.[0]?.id ?? 0),
                                  debit: vnd ? (next === 'CUSTOMER' ? vnd : '0') : x.credit,
                                  credit: vnd ? (next === 'SUPPLIER' ? vnd : '0') : x.debit,
                                };
                              }),
                            )
                          }
                        />
                      ),
                    },
                    {
                      title: 'Đối tượng',
                      dataIndex: 'partner_id',
                      width: 210,
                      render: (val: number, r) => {
                        const list =
                          r.partner_type === 'CUSTOMER'
                            ? (customersQuery.data ?? [])
                            : (suppliersQuery.data ?? []);
                        return (
                          <Select
                            showSearch
                            style={{ width: '100%' }}
                            value={val || undefined}
                            options={list.map((p) => ({
                              label: `${p.code} — ${p.name}`,
                              value: p.id,
                            }))}
                            onChange={(next) =>
                              setArApRows((prev) =>
                                prev.map((x) =>
                                  x._rowKey === r._rowKey ? { ...x, partner_id: next } : x,
                                ),
                              )
                            }
                          />
                        );
                      },
                    },
                    {
                      title: 'TK Công nợ',
                      dataIndex: 'account_code',
                      width: 110,
                      render: (val: string, r) => (
                        <Select
                          style={{ width: '100%' }}
                          value={val}
                          options={debtAccounts.map((a) => ({
                            label: a.account_code,
                            value: a.account_code,
                          }))}
                          onChange={(next) =>
                            setArApRows((prev) =>
                              prev.map((x) =>
                                x._rowKey === r._rowKey ? { ...x, account_code: next } : x,
                              ),
                            )
                          }
                        />
                      ),
                    },
                    {
                      title: 'Số chứng từ',
                      dataIndex: 'reference_no',
                      width: 120,
                      render: (val: string, r) => (
                        <Input
                          value={val}
                          onChange={(e) =>
                            setArApRows((prev) =>
                              prev.map((x) =>
                                x._rowKey === r._rowKey ? { ...x, reference_no: e.target.value } : x,
                              ),
                            )
                          }
                        />
                      ),
                    },
                    {
                      title: 'Tiền tệ',
                      dataIndex: 'currency_code',
                      width: 90,
                      render: (val: string, r) => (
                        <Select
                          value={val}
                          style={{ width: '100%' }}
                          options={[
                            { label: 'VND', value: 'VND' },
                            { label: 'USD', value: 'USD' },
                          ]}
                          onChange={(next) =>
                            setArApRows((prev) =>
                              prev.map((x) =>
                                x._rowKey === r._rowKey
                                  ? {
                                      ...x,
                                      currency_code: next,
                                      exchange_rate: next === 'VND' ? '1' : x.exchange_rate,
                                    }
                                  : x,
                              ),
                            )
                          }
                        />
                      ),
                    },
                    {
                      title: 'Tỷ giá',
                      dataIndex: 'exchange_rate',
                      width: 100,
                      render: (val: string, r) => (
                        <Input
                          value={val}
                          disabled={r.currency_code === 'VND'}
                          onChange={(e) => {
                            if (isValidDecimalInput(e.target.value)) {
                              const nextRate = e.target.value || '1';
                              setArApRows((prev) =>
                                prev.map((x) => {
                                  if (x._rowKey !== r._rowKey) return x;
                                  const hasFx =
                                    x.currency_code !== 'VND' &&
                                    x.foreign_amount &&
                                    parseScaled4(x.foreign_amount) > 0n;
                                  const vnd = hasFx
                                    ? computeFxVndString(x.foreign_amount!, nextRate)
                                    : null;
                                  return {
                                    ...x,
                                    exchange_rate: nextRate,
                                    ...(vnd
                                      ? {
                                          debit: x.partner_type === 'CUSTOMER' ? vnd : '0',
                                          credit: x.partner_type === 'SUPPLIER' ? vnd : '0',
                                        }
                                      : {}),
                                  };
                                }),
                              );
                            }
                          }}
                        />
                      ),
                    },
                    {
                      title: 'Nguyên tệ',
                      dataIndex: 'foreign_amount',
                      width: 110,
                      render: (val: string | null, r) => (
                        <Input
                          value={val ?? ''}
                          disabled={r.currency_code === 'VND'}
                          onChange={(e) => {
                            if (isValidDecimalInput(e.target.value)) {
                              const fc = e.target.value || null;
                              const vnd = fc ? computeFxVndString(fc, r.exchange_rate) : '0';
                              setArApRows((prev) =>
                                prev.map((x) =>
                                  x._rowKey === r._rowKey
                                    ? {
                                        ...x,
                                        foreign_amount: fc,
                                        debit: r.partner_type === 'CUSTOMER' ? vnd : '0',
                                        credit: r.partner_type === 'SUPPLIER' ? vnd : '0',
                                      }
                                    : x,
                                ),
                              );
                            }
                          }}
                        />
                      ),
                    },
                    {
                      title: 'Dư Nợ (VND)',
                      dataIndex: 'debit',
                      width: 130,
                      render: (val: string, r) => (
                        <Input
                          value={val}
                          onChange={(e) => {
                            if (isValidDecimalInput(e.target.value)) {
                              const v = e.target.value || '0';
                              setArApRows((prev) =>
                                prev.map((x) =>
                                  x._rowKey === r._rowKey ? { ...x, debit: v, credit: '0' } : x,
                                ),
                              );
                            }
                          }}
                        />
                      ),
                    },
                    {
                      title: 'Dư Có (VND)',
                      dataIndex: 'credit',
                      width: 130,
                      render: (val: string, r) => (
                        <Input
                          value={val}
                          onChange={(e) => {
                            if (isValidDecimalInput(e.target.value)) {
                              const v = e.target.value || '0';
                              setArApRows((prev) =>
                                prev.map((x) =>
                                  x._rowKey === r._rowKey ? { ...x, credit: v, debit: '0' } : x,
                                ),
                              );
                            }
                          }}
                        />
                      ),
                    },
                    {
                      title: '',
                      width: 60,
                      render: (_, r) => (
                        <Button
                          size="small"
                          danger
                          type="link"
                          onClick={() =>
                            setArApRows((prev) => prev.filter((x) => x._rowKey !== r._rowKey))
                          }
                        >
                          Xóa
                        </Button>
                      ),
                    },
                  ]}
                />
              </Space>
            ),
          },
          {
            key: 'inventory',
            label: `3. Tồn kho đầu kỳ (${invRows.length})`,
            children: (
              <Space direction="vertical" style={{ width: '100%' }}>
                <Button
                  onClick={() => {
                    const firstItem = itemsQuery.data?.[0];
                    setInvRows((prev) => [
                      ...prev,
                      {
                        _rowKey: `inv-${Date.now()}-${prev.length}`,
                        warehouse_id: warehousesQuery.data?.[0]?.id ?? 0,
                        item_id: firstItem?.id ?? 0,
                        account_code: firstItem?.gl_inventory_account ?? '156',
                        qty_on_hand: '0',
                        total_value: '0',
                      },
                    ]);
                  }}
                >
                  + Thêm tồn kho đầu kỳ
                </Button>
                <Table<InvGridRow>
                  rowKey="_rowKey"
                  size="small"
                  pagination={false}
                  scroll={{ x: 860 }}
                  dataSource={invRows}
                  columns={[
                    {
                      title: 'Kho',
                      dataIndex: 'warehouse_id',
                      width: 190,
                      render: (val: number, r) => (
                        <Select
                          showSearch
                          style={{ width: '100%' }}
                          value={val || undefined}
                          options={(warehousesQuery.data ?? []).map((w) => ({
                            label: `${w.code} — ${w.name}`,
                            value: w.id,
                          }))}
                          onChange={(next) =>
                            setInvRows((prev) =>
                              prev.map((x) =>
                                x._rowKey === r._rowKey ? { ...x, warehouse_id: next } : x,
                              ),
                            )
                          }
                        />
                      ),
                    },
                    {
                      title: 'Vật tư / Hàng hóa',
                      dataIndex: 'item_id',
                      width: 240,
                      render: (val: number, r) => (
                        <Select
                          showSearch
                          style={{ width: '100%' }}
                          value={val || undefined}
                          options={(itemsQuery.data ?? []).map((it) => ({
                            label: `${it.sku} — ${it.name}`,
                            value: it.id,
                          }))}
                          onChange={(next) => {
                            const found = itemsQuery.data?.find((it) => it.id === next);
                            setInvRows((prev) =>
                              prev.map((x) =>
                                x._rowKey === r._rowKey
                                  ? {
                                      ...x,
                                      item_id: next,
                                      account_code: found?.gl_inventory_account ?? x.account_code,
                                    }
                                  : x,
                              ),
                            );
                          }}
                        />
                      ),
                    },
                    {
                      title: 'TK Kho',
                      dataIndex: 'account_code',
                      width: 120,
                      render: (val: string, r) => (
                        <Select
                          style={{ width: '100%' }}
                          value={val}
                          options={invAccounts.map((a) => ({
                            label: a.account_code,
                            value: a.account_code,
                          }))}
                          onChange={(next) =>
                            setInvRows((prev) =>
                              prev.map((x) =>
                                x._rowKey === r._rowKey ? { ...x, account_code: next } : x,
                              ),
                            )
                          }
                        />
                      ),
                    },
                    {
                      title: 'Số lượng tồn',
                      dataIndex: 'qty_on_hand',
                      width: 130,
                      render: (val: string, r) => (
                        <Input
                          value={val}
                          onChange={(e) => {
                            if (isValidDecimalInput(e.target.value)) {
                              const v = e.target.value || '0';
                              setInvRows((prev) =>
                                prev.map((x) =>
                                  x._rowKey === r._rowKey ? { ...x, qty_on_hand: v } : x,
                                ),
                              );
                            }
                          }}
                        />
                      ),
                    },
                    {
                      title: 'Giá trị tồn (VND)',
                      dataIndex: 'total_value',
                      width: 150,
                      render: (val: string, r) => (
                        <Input
                          value={val}
                          onChange={(e) => {
                            if (isValidDecimalInput(e.target.value)) {
                              const v = e.target.value || '0';
                              setInvRows((prev) =>
                                prev.map((x) =>
                                  x._rowKey === r._rowKey ? { ...x, total_value: v } : x,
                                ),
                              );
                            }
                          }}
                        />
                      ),
                    },
                    {
                      title: '',
                      width: 60,
                      render: (_, r) => (
                        <Button
                          size="small"
                          danger
                          type="link"
                          onClick={() =>
                            setInvRows((prev) => prev.filter((x) => x._rowKey !== r._rowKey))
                          }
                        >
                          Xóa
                        </Button>
                      ),
                    },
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
