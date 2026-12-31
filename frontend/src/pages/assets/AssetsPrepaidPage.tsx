import { useMemo, useState } from 'react';
import {
  Alert,
  Button,
  Card,
  Col,
  DatePicker,
  Form,
  Input,
  InputNumber,
  Modal,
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
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import {
  assetsApi,
  mdmApi,
  setupApi,
  type CreateFixedAssetPayload,
  type CreatePrepaidExpensePayload,
  type DisposeAssetPayload,
  type FixedAssetDisposalDto,
  type FixedAssetDto,
  type PeriodRunResponseDto,
  type PrepaidExpenseDto,
} from '../../api/client';
import {
  addDecimalStrings,
  formatVnd,
  getErrorMessage,
  isNonNegativeDecimal,
  isPositiveDecimal,
  isZeroDecimal,
  makeIdempotencyKey,
  subDecimalStrings,
  toPeriodCode,
} from '../reporting/format';
import { AssetCardDrawer } from './AssetCardDrawer';
import { AssetRegisterS21Tab } from './AssetRegisterS21Tab';
import { DepreciationScheduleTab } from './DepreciationScheduleTab';

type AssetStatusFilter = 'ALL' | 'ACTIVE' | 'FULLY_DEPRECIATED' | 'DISPOSED';

export function AssetsPrepaidPage({ activePeriod }: { activePeriod: string }) {
  const periodCode = toPeriodCode(activePeriod);
  const queryClient = useQueryClient();
  const [assetModalOpen, setAssetModalOpen] = useState(false);
  const [prepaidModalOpen, setPrepaidModalOpen] = useState(false);
  const [disposeTarget, setDisposeTarget] = useState<FixedAssetDto | null>(null);
  const [selectedAssetId, setSelectedAssetId] = useState<number | null>(null);
  const [search, setSearch] = useState('');
  const [statusFilter, setStatusFilter] = useState<AssetStatusFilter>('ALL');
  const [depKey, setDepKey] = useState<string>(makeIdempotencyKey);
  const [amortKey, setAmortKey] = useState<string>(makeIdempotencyKey);
  const [disposeKey, setDisposeKey] = useState<string>(makeIdempotencyKey);
  const [lastRun, setLastRun] = useState<{ kind: string; res: PeriodRunResponseDto } | null>(null);
  const [assetForm] = Form.useForm();
  const [prepaidForm] = Form.useForm();
  const [disposeForm] = Form.useForm();

  const disposalDateWatch = Form.useWatch('disposal_date', disposeForm) as
    | { format: (f: string) => string }
    | undefined;
  const proceedsWatch = (Form.useWatch('proceeds_amount', disposeForm) as string | undefined) ?? '0';
  const settlementAccountWatch = Form.useWatch('settlement_account', disposeForm) as
    | '1111'
    | '1121'
    | '131'
    | undefined;

  const assetsQuery = useQuery({
    queryKey: ['fixed-assets'],
    queryFn: assetsApi.listFixedAssets,
  });

  const disposalsQuery = useQuery({
    queryKey: ['assets', 'disposals'],
    queryFn: assetsApi.listDisposals,
  });

  const periodsQuery = useQuery({
    queryKey: ['accounting', 'periods'],
    queryFn: setupApi.listPeriods,
  });

  const customersQuery = useQuery({
    queryKey: ['mdm', 'customers'],
    queryFn: mdmApi.listCustomers,
    enabled: Boolean(disposeTarget),
  });

  const prepaidsQuery = useQuery({
    queryKey: ['prepaid-expenses'],
    queryFn: assetsApi.listPrepaidExpenses,
  });

  const createAssetMutation = useMutation({
    mutationFn: (payload: CreateFixedAssetPayload) => assetsApi.createFixedAsset(payload),
    onSuccess: () => {
      void message.success('Đã ghi tăng Tài sản cố định');
      setAssetModalOpen(false);
      assetForm.resetFields();
      void queryClient.invalidateQueries({ queryKey: ['fixed-assets'] });
    },
    onError: (err) => void message.error(getErrorMessage(err)),
  });

  const createPrepaidMutation = useMutation({
    mutationFn: (payload: CreatePrepaidExpensePayload) => assetsApi.createPrepaidExpense(payload),
    onSuccess: () => {
      void message.success('Đã ghi nhận Chi phí trả trước (242)');
      setPrepaidModalOpen(false);
      prepaidForm.resetFields();
      void queryClient.invalidateQueries({ queryKey: ['prepaid-expenses'] });
    },
    onError: (err) => void message.error(getErrorMessage(err)),
  });

  const depreciateMutation = useMutation({
    mutationFn: () => assetsApi.depreciatePeriod(periodCode, depKey),
    onSuccess: (res) => {
      setLastRun({ kind: 'Khấu hao TSCĐ', res });
      setDepKey(makeIdempotencyKey());
      void message.success(`Đã chạy khấu hao kỳ ${res.period_code}`);
      void queryClient.invalidateQueries({ queryKey: ['fixed-assets'] });
      void queryClient.invalidateQueries({ queryKey: ['assets', 'depreciation-schedule'] });
    },
    onError: (err) => void message.error(getErrorMessage(err)),
  });

  const amortizeMutation = useMutation({
    mutationFn: () => assetsApi.amortizePeriod(periodCode, amortKey),
    onSuccess: (res) => {
      setLastRun({ kind: 'Phân bổ CP trả trước', res });
      setAmortKey(makeIdempotencyKey());
      void message.success(`Đã chạy phân bổ kỳ ${res.period_code}`);
      void queryClient.invalidateQueries({ queryKey: ['prepaid-expenses'] });
    },
    onError: (err) => void message.error(getErrorMessage(err)),
  });

  const disposeMutation = useMutation({
    mutationFn: ({ id, payload }: { id: number; payload: DisposeAssetPayload }) =>
      assetsApi.disposeAsset(id, payload),
    onSuccess: (res) => {
      setDisposeKey(makeIdempotencyKey());
      setDisposeTarget(null);
      disposeForm.resetFields();
      void message.success(`Đã thanh lý TSCĐ (Chứng từ #${res.voucher_id})`);
      void queryClient.invalidateQueries({ queryKey: ['fixed-assets'] });
      void queryClient.invalidateQueries({ queryKey: ['assets', 'disposals'] });
    },
    onError: (err) => void message.error(getErrorMessage(err)),
  });

  const selectedDisposalIso = disposalDateWatch ? disposalDateWatch.format('YYYY-MM-DD') : '';
  const disposalMatchedPeriod = selectedDisposalIso
    ? (periodsQuery.data ?? []).find(
        (p) => p.start_date <= selectedDisposalIso && selectedDisposalIso <= p.end_date,
      )
    : undefined;
  const isDisposalPeriodClosed = Boolean(disposalMatchedPeriod?.is_closed);
  const hasPositiveProceeds = isPositiveDecimal(proceedsWatch || '0');

  const assetsList = useMemo(
    () => (Array.isArray(assetsQuery.data) ? assetsQuery.data : []),
    [assetsQuery.data],
  );
  const disposalsList = useMemo(
    () => (Array.isArray(disposalsQuery.data) ? disposalsQuery.data : []),
    [disposalsQuery.data],
  );
  const disposedAssetIds = useMemo(
    () => new Set(disposalsList.map((d) => d.asset_id)),
    [disposalsList],
  );

  const kpis = useMemo(() => {
    let totalOriginal = '0';
    let totalAccum = '0';
    let totalNbv = '0';
    let activeCount = 0;

    for (const asset of assetsList) {
      totalOriginal = addDecimalStrings(totalOriginal, asset.original_cost);
      totalAccum = addDecimalStrings(totalAccum, asset.accumulated_depreciation);
      totalNbv = addDecimalStrings(totalNbv, asset.remaining_nbv);
      if (asset.is_active && !disposedAssetIds.has(asset.id) && !isZeroDecimal(asset.remaining_nbv)) {
        activeCount += 1;
      }
    }

    return {
      totalOriginal,
      totalAccum,
      totalNbv,
      activeCount,
    };
  }, [assetsList, disposedAssetIds]);

  const filteredAssets = useMemo(() => {
    const q = search.trim().toLowerCase();
    return assetsList.filter((asset) => {
      if (q && !asset.code.toLowerCase().includes(q) && !asset.name.toLowerCase().includes(q)) {
        return false;
      }
      const isDisposed = disposedAssetIds.has(asset.id);
      const isFullyDep = isZeroDecimal(asset.remaining_nbv);
      if (statusFilter === 'DISPOSED') return isDisposed;
      if (statusFilter === 'FULLY_DEPRECIATED') return !isDisposed && isFullyDep;
      if (statusFilter === 'ACTIVE') return !isDisposed && asset.is_active && !isFullyDep;
      return true;
    });
  }, [assetsList, disposedAssetIds, search, statusFilter]);

  return (
    <Card
      title={
        <Typography.Title level={4} style={{ margin: 0 }}>
          Tài sản cố định (211/214) &amp; CP trả trước (242)
        </Typography.Title>
      }
      styles={{
        header: { flexWrap: 'wrap', gap: 8, paddingTop: 12, paddingBottom: 12 },
        title: { flex: '1 1 auto', overflow: 'visible', whiteSpace: 'normal' },
      }}
    >
      {lastRun && (
        <Alert
          type="success"
          showIcon
          closable
          onClose={() => setLastRun(null)}
          style={{ marginBottom: 16 }}
          message={`${lastRun.kind} kỳ ${lastRun.res.period_code}: ${formatVnd(lastRun.res.total_amount)} (${lastRun.res.item_count} mục)`}
          description={
            <>
              {lastRun.res.voucher_id ? `Chứng từ #${lastRun.res.voucher_id}` : 'Không có số phát sinh'}
              {lastRun.res.replayed ? ' · Idempotent replay' : ''}
            </>
          }
        />
      )}

      <Row gutter={[16, 12]} style={{ marginBottom: 16 }}>
        <Col xs={12} sm={6}>
          <Card size="small" style={{ height: '100%' }}>
            <Statistic
              title="Tổng Nguyên giá"
              value={formatVnd(kpis.totalOriginal)}
              formatter={(v) => String(v)}
            />
          </Card>
        </Col>
        <Col xs={12} sm={6}>
          <Card size="small" style={{ height: '100%' }}>
            <Statistic
              title="Đã khấu hao lũy kế"
              value={formatVnd(kpis.totalAccum)}
              formatter={(v) => String(v)}
            />
          </Card>
        </Col>
        <Col xs={12} sm={6}>
          <Card size="small" style={{ height: '100%' }}>
            <Statistic
              title="Giá trị còn lại"
              value={formatVnd(kpis.totalNbv)}
              formatter={(v) => String(v)}
            />
          </Card>
        </Col>
        <Col xs={12} sm={6}>
          <Card size="small" style={{ height: '100%' }}>
            <Statistic
              title="Đang khấu hao"
              value={kpis.activeCount}
              formatter={(v) => String(v)}
            />
          </Card>
        </Col>
      </Row>

      <Tabs
        items={[
          {
            key: 'assets',
            label: 'Tài sản cố định (211/214)',
            children: (
              <Space direction="vertical" style={{ width: '100%' }} size="middle">
                <Space wrap style={{ width: '100%', justifyContent: 'space-between' }}>
                  <Space wrap>
                    <Input.Search
                      allowClear
                      placeholder="Tìm mã hoặc tên TSCĐ..."
                      value={search}
                      onChange={(e) => setSearch(e.target.value)}
                      style={{ width: 240 }}
                    />
                    <Select<AssetStatusFilter>
                      value={statusFilter}
                      onChange={setStatusFilter}
                      style={{ width: 185 }}
                      options={[
                        { value: 'ALL', label: 'Tất cả trạng thái' },
                        { value: 'ACTIVE', label: 'Đang khấu hao' },
                        { value: 'FULLY_DEPRECIATED', label: 'Đã khấu hao hết' },
                        { value: 'DISPOSED', label: 'Đã ghi giảm / Thanh lý' },
                      ]}
                    />
                  </Space>
                  <Space>
                    <Button type="primary" onClick={() => setAssetModalOpen(true)}>
                      Ghi tăng TSCĐ
                    </Button>
                    <Button
                      disabled={!periodCode}
                      loading={depreciateMutation.isPending}
                      onClick={() => depreciateMutation.mutate()}
                    >
                      Chạy khấu hao kỳ {periodCode || '...'}
                    </Button>
                  </Space>
                </Space>

                {assetsQuery.isError && (
                  <Alert type="error" showIcon message={getErrorMessage(assetsQuery.error)} />
                )}

                <Table<FixedAssetDto>
                  rowKey="id"
                  size="small"
                  scroll={{ x: 'max-content' }}
                  loading={assetsQuery.isLoading}
                  dataSource={filteredAssets}
                  columns={[
                    {
                      title: 'Mã TS',
                      dataIndex: 'code',
                      width: 110,
                      render: (code: string, record) => (
                        <Button
                          type="link"
                          size="small"
                          style={{ padding: 0 }}
                          onClick={() => setSelectedAssetId(record.id)}
                        >
                          {code}
                        </Button>
                      ),
                    },
                    { title: 'Tên tài sản', dataIndex: 'name' },
                    { title: 'TK TS', dataIndex: 'asset_account', width: 70 },
                    { title: 'TK KH', dataIndex: 'accum_account', width: 70 },
                    { title: 'TK CP', dataIndex: 'expense_account', width: 70 },
                    {
                      title: 'Nguyên giá',
                      dataIndex: 'original_cost',
                      align: 'right',
                      render: (v: string) => formatVnd(v),
                    },
                    {
                      title: 'KH lũy kế',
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
                    { title: 'Số tháng', dataIndex: 'useful_life_months', width: 85, align: 'right' },
                    { title: 'Ngày bắt đầu', dataIndex: 'start_date', width: 110 },
                    {
                      title: 'Trạng thái',
                      dataIndex: 'is_active',
                      width: 120,
                      render: (v: boolean, record) => {
                        if (disposedAssetIds.has(record.id)) {
                          return <Tag color="red">Đã ghi giảm</Tag>;
                        }
                        return v ? <Tag color="green">Đang dùng</Tag> : <Tag>Đã ngừng</Tag>;
                      },
                    },
                    {
                      title: 'Thao tác',
                      width: 165,
                      render: (_, record) => (
                        <Space size={6}>
                          <Button size="small" onClick={() => setSelectedAssetId(record.id)}>
                            Thẻ TS
                          </Button>
                          <Button
                            size="small"
                            danger
                            disabled={!record.is_active || disposedAssetIds.has(record.id)}
                            onClick={() => {
                              setDisposeKey(makeIdempotencyKey());
                              disposeForm.resetFields();
                              disposeForm.setFieldsValue({
                                proceeds_amount: '0',
                                vat_rate: '0.10',
                                settlement_account: '1121',
                              });
                              setDisposeTarget(record);
                            }}
                          >
                            Thanh lý
                          </Button>
                        </Space>
                      ),
                    },
                  ]}
                />
              </Space>
            ),
          },
          {
            key: 'depreciation',
            label: 'Bảng tính khấu hao',
            children: (
              <DepreciationScheduleTab
                defaultPeriod={periodCode}
                periods={Array.isArray(periodsQuery.data) ? periodsQuery.data : []}
                periodsError={periodsQuery.isError ? periodsQuery.error : null}
                onRunDepreciation={() => depreciateMutation.mutate()}
                isRunning={depreciateMutation.isPending}
              />
            ),
          },
          {
            key: 'disposals',
            label: 'Lịch sử thanh lý',
            children: (
              <Space direction="vertical" style={{ width: '100%' }} size="middle">
                {disposalsQuery.isError && (
                  <Alert type="error" showIcon message={getErrorMessage(disposalsQuery.error)} />
                )}
                <Table<FixedAssetDisposalDto>
                  rowKey="id"
                  size="small"
                  scroll={{ x: 'max-content' }}
                  loading={disposalsQuery.isLoading}
                  dataSource={disposalsList}
                  locale={{ emptyText: 'Chưa có chứng từ ghi giảm / thanh lý TSCĐ.' }}
                  columns={[
                    { title: 'Ngày thanh lý', dataIndex: 'disposal_date', width: 115 },
                    { title: 'Kỳ', dataIndex: 'period_code', width: 90 },
                    { title: 'Lý do', dataIndex: 'reason' },
                    {
                      title: 'Nguyên giá',
                      dataIndex: 'original_cost',
                      align: 'right',
                      render: (v: string) => formatVnd(v),
                    },
                    {
                      title: 'KH lũy kế',
                      dataIndex: 'accumulated_depreciation',
                      align: 'right',
                      render: (v: string) => formatVnd(v),
                    },
                    {
                      title: 'GT còn lại (811)',
                      dataIndex: 'net_book_value',
                      align: 'right',
                      render: (v: string) => formatVnd(v),
                    },
                    {
                      title: 'Thu thanh lý (711)',
                      dataIndex: 'proceeds_amount',
                      align: 'right',
                      render: (v: string) => formatVnd(v),
                    },
                    {
                      title: 'Thuế GTGT',
                      dataIndex: 'vat_amount',
                      align: 'right',
                      render: (v: string) => formatVnd(v),
                    },
                    {
                      title: 'Chứng từ',
                      dataIndex: 'voucher_id',
                      width: 95,
                      render: (v: number) => `#${v}`,
                    },
                  ]}
                />
              </Space>
            ),
          },
          {
            key: 's21',
            label: 'Sổ TSCĐ (S21-DN)',
            children: <AssetRegisterS21Tab assets={assetsList} disposals={disposalsList} />,
          },
          {
            key: 'prepaid',
            label: 'Chi phí trả trước (242)',
            children: (
              <Space direction="vertical" style={{ width: '100%' }} size="middle">
                <Space>
                  <Button type="primary" onClick={() => setPrepaidModalOpen(true)}>
                    Thêm CP trả trước (242)
                  </Button>
                  <Button
                    disabled={!periodCode}
                    loading={amortizeMutation.isPending}
                    onClick={() => amortizeMutation.mutate()}
                  >
                    Chạy phân bổ kỳ {periodCode || '...'}
                  </Button>
                </Space>

                {prepaidsQuery.isError && (
                  <Alert type="error" showIcon message={getErrorMessage(prepaidsQuery.error)} />
                )}

                <Table<PrepaidExpenseDto>
                  rowKey="id"
                  size="small"
                  loading={prepaidsQuery.isLoading}
                  dataSource={prepaidsQuery.data ?? []}
                  columns={[
                    { title: 'Mã CP', dataIndex: 'code', width: 110 },
                    { title: 'Tên khoản mục', dataIndex: 'name' },
                    { title: 'TK 242', dataIndex: 'prepaid_account', width: 80 },
                    { title: 'TK CP', dataIndex: 'expense_account', width: 80 },
                    {
                      title: 'Tổng chi phí',
                      dataIndex: 'total_amount',
                      align: 'right',
                      render: (v: string) => formatVnd(v),
                    },
                    {
                      title: 'Đã phân bổ',
                      dataIndex: 'amortized_amount',
                      align: 'right',
                      render: (v: string) => formatVnd(v),
                    },
                    {
                      title: 'Còn lại',
                      dataIndex: 'remaining_amount',
                      align: 'right',
                      render: (v: string) => formatVnd(v),
                    },
                    { title: 'Số tháng', dataIndex: 'useful_life_months', width: 90, align: 'right' },
                    { title: 'Ngày bắt đầu', dataIndex: 'start_date', width: 115 },
                  ]}
                />
              </Space>
            ),
          },
        ]}
      />

      <Modal
        title="Ghi tăng Tài sản cố định"
        open={assetModalOpen}
        destroyOnHidden
        onCancel={() => setAssetModalOpen(false)}
        onOk={() => assetForm.submit()}
        confirmLoading={createAssetMutation.isPending}
      >
        <Form
          form={assetForm}
          layout="vertical"
          initialValues={{
            asset_account: '211',
            accum_account: '214',
            expense_account: '642',
            opening_accumulated_depreciation: '0',
          }}
          onFinish={(vals: {
            code: string;
            name: string;
            asset_account: string;
            accum_account: string;
            expense_account: string;
            original_cost: string;
            opening_accumulated_depreciation?: string;
            useful_life_months: number;
            start_date: { format: (f: string) => string };
          }) => {
            const openingAccum = (vals.opening_accumulated_depreciation ?? '0').trim() || '0';
            createAssetMutation.mutate({
              code: vals.code.trim(),
              name: vals.name.trim(),
              asset_account: vals.asset_account.trim(),
              accum_account: vals.accum_account.trim(),
              expense_account: vals.expense_account.trim(),
              original_cost: vals.original_cost.trim(),
              opening_accumulated_depreciation: openingAccum,
              useful_life_months: vals.useful_life_months,
              start_date: vals.start_date.format('YYYY-MM-DD'),
            });
          }}
        >
          <Form.Item name="code" label="Mã TSCĐ" rules={[{ required: true }]}>
            <Input placeholder="TSCD-01" />
          </Form.Item>
          <Form.Item name="name" label="Tên TSCĐ" rules={[{ required: true }]}>
            <Input placeholder="Máy chủ Dell PowerEdge" />
          </Form.Item>
          <Space style={{ width: '100%' }}>
            <Form.Item name="asset_account" label="TK Nguyên giá" rules={[{ required: true }]}>
              <Input />
            </Form.Item>
            <Form.Item name="accum_account" label="TK Hao mòn" rules={[{ required: true }]}>
              <Input />
            </Form.Item>
            <Form.Item name="expense_account" label="TK Chi phí" rules={[{ required: true }]}>
              <Input />
            </Form.Item>
          </Space>
          <Form.Item
            name="original_cost"
            label="Nguyên giá (VND)"
            rules={[
              { required: true },
              {
                validator: (_, v: string) =>
                  !v || isPositiveDecimal(v)
                    ? Promise.resolve()
                    : Promise.reject(new Error('Nguyên giá phải > 0 (tối đa 14 số nguyên + 4 số lẻ)')),
              },
            ]}
          >
            <Input placeholder="36000000" />
          </Form.Item>
          <Form.Item
            name="opening_accumulated_depreciation"
            label="Đã khấu hao lũy kế đầu kỳ (VND)"
            dependencies={['original_cost']}
            rules={[
              {
                validator: (_, v: string) => {
                  if (!v) return Promise.resolve();
                  if (!isNonNegativeDecimal(v)) {
                    return Promise.reject(new Error('Số tiền phải >= 0'));
                  }
                  const costRaw = (assetForm.getFieldValue('original_cost') as string | undefined) ?? '';
                  if (costRaw && isPositiveDecimal(costRaw)) {
                    if (subDecimalStrings(costRaw, v).startsWith('-')) {
                      return Promise.reject(new Error('Không được lớn hơn Nguyên giá'));
                    }
                  }
                  return Promise.resolve();
                },
              },
            ]}
          >
            <Input placeholder="0" />
          </Form.Item>
          <Form.Item name="useful_life_months" label="Thời gian khấu hao (tháng)" rules={[{ required: true }]}>
            <InputNumber min={1} max={600} style={{ width: '100%' }} />
          </Form.Item>
          <Form.Item name="start_date" label="Ngày bắt đầu tính KH" rules={[{ required: true }]}>
            <DatePicker style={{ width: '100%' }} format="YYYY-MM-DD" />
          </Form.Item>
        </Form>
      </Modal>

      <Modal
        title="Thêm Chi phí trả trước (242)"
        open={prepaidModalOpen}
        destroyOnHidden
        onCancel={() => setPrepaidModalOpen(false)}
        onOk={() => prepaidForm.submit()}
        confirmLoading={createPrepaidMutation.isPending}
      >
        <Form
          form={prepaidForm}
          layout="vertical"
          initialValues={{ prepaid_account: '242', expense_account: '642' }}
          onFinish={(vals: {
            code: string;
            name: string;
            prepaid_account: string;
            expense_account: string;
            total_amount: string;
            useful_life_months: number;
            start_date: { format: (f: string) => string };
          }) => {
            createPrepaidMutation.mutate({
              code: vals.code.trim(),
              name: vals.name.trim(),
              prepaid_account: vals.prepaid_account.trim(),
              expense_account: vals.expense_account.trim(),
              total_amount: vals.total_amount.trim(),
              useful_life_months: vals.useful_life_months,
              start_date: vals.start_date.format('YYYY-MM-DD'),
            });
          }}
        >
          <Form.Item name="code" label="Mã khoản mục" rules={[{ required: true }]}>
            <Input placeholder="CPTT-01" />
          </Form.Item>
          <Form.Item name="name" label="Tên chi phí trả trước" rules={[{ required: true }]}>
            <Input placeholder="Tiền thuê văn phòng 12 tháng" />
          </Form.Item>
          <Space style={{ width: '100%' }}>
            <Form.Item name="prepaid_account" label="TK 242" rules={[{ required: true }]}>
              <Input />
            </Form.Item>
            <Form.Item name="expense_account" label="TK Chi phí" rules={[{ required: true }]}>
              <Input />
            </Form.Item>
          </Space>
          <Form.Item
            name="total_amount"
            label="Tổng chi phí (VND)"
            rules={[
              { required: true },
              {
                validator: (_, v: string) =>
                  !v || isPositiveDecimal(v)
                    ? Promise.resolve()
                    : Promise.reject(new Error('Tổng chi phí phải > 0 (tối đa 14 số nguyên + 4 số lẻ)')),
              },
            ]}
          >
            <Input placeholder="24000000" />
          </Form.Item>
          <Form.Item name="useful_life_months" label="Số kỳ phân bổ (tháng)" rules={[{ required: true }]}>
            <InputNumber min={1} max={120} style={{ width: '100%' }} />
          </Form.Item>
          <Form.Item name="start_date" label="Ngày bắt đầu phân bổ" rules={[{ required: true }]}>
            <DatePicker style={{ width: '100%' }} format="YYYY-MM-DD" />
          </Form.Item>
        </Form>
      </Modal>

      <Modal
        title={`Thanh lý / Nhượng bán TSCĐ: ${disposeTarget ? `${disposeTarget.code} — ${disposeTarget.name}` : ''}`}
        open={Boolean(disposeTarget)}
        destroyOnHidden
        onCancel={() => setDisposeTarget(null)}
        onOk={() => disposeForm.submit()}
        okButtonProps={{ danger: true, disabled: isDisposalPeriodClosed }}
        confirmLoading={disposeMutation.isPending}
      >
        {isDisposalPeriodClosed && (
          <Alert
            type="error"
            showIcon
            style={{ marginBottom: 12 }}
            message={`Kỳ ${disposalMatchedPeriod?.period_code ?? ''} đã khóa sổ — không thể thanh lý TSCĐ`}
          />
        )}
        {periodsQuery.isError && (
          <Alert type="error" showIcon style={{ marginBottom: 12 }} message={getErrorMessage(periodsQuery.error)} />
        )}
        {customersQuery.isError && (
          <Alert type="error" showIcon style={{ marginBottom: 12 }} message={getErrorMessage(customersQuery.error)} />
        )}
        <Form
          form={disposeForm}
          layout="vertical"
          onFinish={(vals: {
            disposal_date: { format: (f: string) => string };
            reason: string;
            proceeds_amount?: string;
            vat_rate?: string;
            settlement_account?: '1111' | '1121' | '131';
            customer_id?: number;
          }) => {
            if (!disposeTarget || isDisposalPeriodClosed) return;
            const proceeds = (vals.proceeds_amount ?? '0').trim() || '0';
            const positive = isPositiveDecimal(proceeds);
            disposeMutation.mutate({
              id: disposeTarget.id,
              payload: {
                disposal_date: vals.disposal_date.format('YYYY-MM-DD'),
                reason: vals.reason.trim(),
                proceeds_amount: proceeds,
                vat_rate: positive ? vals.vat_rate : '0',
                settlement_account: positive ? vals.settlement_account : undefined,
                customer_id:
                  positive && vals.settlement_account === '131' ? vals.customer_id : undefined,
                idempotency_key: disposeKey,
              },
            });
          }}
        >
          <Form.Item name="disposal_date" label="Ngày thanh lý" rules={[{ required: true }]}>
            <DatePicker style={{ width: '100%' }} format="YYYY-MM-DD" />
          </Form.Item>
          <Form.Item name="reason" label="Lý do thanh lý / nhượng bán" rules={[{ required: true }]}>
            <Input placeholder="Nhượng bán / Hỏng không thể sử dụng" />
          </Form.Item>
          <Form.Item
            name="proceeds_amount"
            label="Giá bán / Thu hồi chưa VAT (VND)"
            rules={[
              {
                validator: (_, v: string) =>
                  !v || isNonNegativeDecimal(v)
                    ? Promise.resolve()
                    : Promise.reject(new Error('Số tiền >= 0 (tối đa 14 số nguyên + 4 số lẻ)')),
              },
            ]}
          >
            <Input placeholder="0" />
          </Form.Item>
          {hasPositiveProceeds && (
            <>
              <Form.Item name="vat_rate" label="Thuế suất GTGT" rules={[{ required: true }]}>
                <Select
                  options={[
                    { value: '0.10', label: '10%' },
                    { value: '0.08', label: '8%' },
                    { value: '0.05', label: '5%' },
                    { value: '0', label: '0%' },
                  ]}
                />
              </Form.Item>
              <Form.Item name="settlement_account" label="Tài khoản thu tiền" rules={[{ required: true }]}>
                <Select
                  options={[
                    { value: '1111', label: '1111 — Tiền mặt' },
                    { value: '1121', label: '1121 — Tiền gửi ngân hàng' },
                    { value: '131', label: '131 — Phải thu khách hàng' },
                  ]}
                />
              </Form.Item>
              {settlementAccountWatch === '131' && (
                <Form.Item name="customer_id" label="Khách hàng (131)" rules={[{ required: true }]}>
                  <Select
                    placeholder="Chọn khách hàng"
                    options={(customersQuery.data ?? []).map((c) => ({
                      value: c.id,
                      label: `${c.code} — ${c.name}`,
                    }))}
                  />
                </Form.Item>
              )}
            </>
          )}
        </Form>
      </Modal>

      <AssetCardDrawer assetId={selectedAssetId} onClose={() => setSelectedAssetId(null)} />
    </Card>
  );
}
