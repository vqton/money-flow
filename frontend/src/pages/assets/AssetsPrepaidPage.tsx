import { useState } from 'react';
import {
  Alert,
  Button,
  Card,
  DatePicker,
  Form,
  Input,
  InputNumber,
  Modal,
  Space,
  Table,
  Tabs,
  Tag,
  Typography,
  message,
} from 'antd';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import {
  assetsApi,
  type CreateFixedAssetPayload,
  type CreatePrepaidExpensePayload,
  type FixedAssetDto,
  type PeriodRunResponseDto,
  type PrepaidExpenseDto,
} from '../../api/client';
import {
  formatVnd,
  getErrorMessage,
  isPositiveDecimal,
  makeIdempotencyKey,
  toPeriodCode,
} from '../reporting/format';

export function AssetsPrepaidPage({ activePeriod }: { activePeriod: string }) {
  const periodCode = toPeriodCode(activePeriod);
  const queryClient = useQueryClient();
  const [assetModalOpen, setAssetModalOpen] = useState(false);
  const [prepaidModalOpen, setPrepaidModalOpen] = useState(false);
  const [depKey, setDepKey] = useState<string>(makeIdempotencyKey);
  const [amortKey, setAmortKey] = useState<string>(makeIdempotencyKey);
  const [lastRun, setLastRun] = useState<{ kind: string; res: PeriodRunResponseDto } | null>(null);
  const [assetForm] = Form.useForm();
  const [prepaidForm] = Form.useForm();

  const assetsQuery = useQuery({
    queryKey: ['fixed-assets'],
    queryFn: assetsApi.listFixedAssets,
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

  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Tài sản cố định (211/214) &amp; CP trả trước (242)</Typography.Title>}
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

      <Tabs
        items={[
          {
            key: 'assets',
            label: 'Tài sản cố định (211/214)',
            children: (
              <Space direction="vertical" style={{ width: '100%' }} size="middle">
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

                {assetsQuery.isError && (
                  <Alert type="error" showIcon message={getErrorMessage(assetsQuery.error)} />
                )}

                <Table<FixedAssetDto>
                  rowKey="id"
                  size="small"
                  loading={assetsQuery.isLoading}
                  dataSource={assetsQuery.data ?? []}
                  columns={[
                    { title: 'Mã TS', dataIndex: 'code', width: 110 },
                    { title: 'Tên tài sản', dataIndex: 'name' },
                    { title: 'TK TS', dataIndex: 'asset_account', width: 80 },
                    { title: 'TK KH', dataIndex: 'accum_account', width: 80 },
                    { title: 'TK CP', dataIndex: 'expense_account', width: 80 },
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
                    { title: 'Số tháng', dataIndex: 'useful_life_months', width: 90, align: 'right' },
                    { title: 'Ngày bắt đầu', dataIndex: 'start_date', width: 115 },
                    {
                      title: 'Trạng thái',
                      dataIndex: 'is_active',
                      width: 100,
                      render: (v: boolean) => (v ? <Tag color="green">Đang dùng</Tag> : <Tag>Ngừng</Tag>),
                    },
                  ]}
                />
              </Space>
            ),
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
        onCancel={() => setAssetModalOpen(false)}
        onOk={() => assetForm.submit()}
        confirmLoading={createAssetMutation.isPending}
      >
        <Form
          form={assetForm}
          layout="vertical"
          initialValues={{ asset_account: '211', accum_account: '214', expense_account: '642' }}
          onFinish={(vals: {
            code: string;
            name: string;
            asset_account: string;
            accum_account: string;
            expense_account: string;
            original_cost: string;
            useful_life_months: number;
            start_date: { format: (f: string) => string };
          }) => {
            createAssetMutation.mutate({
              code: vals.code.trim(),
              name: vals.name.trim(),
              asset_account: vals.asset_account.trim(),
              accum_account: vals.accum_account.trim(),
              expense_account: vals.expense_account.trim(),
              original_cost: vals.original_cost.trim(),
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
    </Card>
  );
}
