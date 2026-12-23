import { useState, type ReactNode } from 'react';
import {
  Alert,
  Button,
  Card,
  Divider,
  Input,
  List,
  Popconfirm,
  Space,
  Spin,
  Steps,
  Tag,
  Typography,
  message,
} from 'antd';
import {
  CheckCircleOutlined,
  CloseCircleOutlined,
  ExclamationCircleOutlined,
  LockOutlined,
  MinusCircleOutlined,
  ReloadOutlined,
} from '@ant-design/icons';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { type HealthCheckItemDto, setupApi, tradingApi } from '../../api/client';

export interface PeriodClosePageProps {
  activePeriod: string;
  isClosed: boolean;
  onLockPeriod: () => void;
  onNavigate?: (path: string) => void;
}

const STATUS_META: Record<
  HealthCheckItemDto['status'],
  { color: string; label: string; icon: ReactNode }
> = {
  PASS: {
    color: 'success',
    label: 'Đạt',
    icon: <CheckCircleOutlined style={{ color: '#16a34a' }} />,
  },
  WARNING: {
    color: 'warning',
    label: 'Cảnh báo',
    icon: <ExclamationCircleOutlined style={{ color: '#d97706' }} />,
  },
  BLOCKED: {
    color: 'error',
    label: 'Chặn khóa sổ',
    icon: <CloseCircleOutlined style={{ color: '#dc2626' }} />,
  },
  NOT_AVAILABLE: {
    color: 'default',
    label: 'Chưa hỗ trợ',
    icon: <MinusCircleOutlined style={{ color: '#64748b' }} />,
  },
};

export function formatCloseError(err: unknown): string {
  const raw = err instanceof Error ? err.message : String(err ?? '');
  if (raw.includes('PERIOD_CLOSE_BLOCKED')) {
    return 'Không thể khóa sổ vì còn vấn đề bắt buộc chưa đạt (ví dụ: chưa tính giá xuất kho hoặc lệch đối chiếu). Vui lòng xử lý các mục Chặn khóa sổ bên dưới rồi bấm Kiểm tra lại.';
  }
  if (raw.includes('PERIOD_ALREADY_CLOSED')) {
    return 'Kỳ kế toán này đã được khóa sổ trước đó. Vui lòng tải lại trạng thái kỳ.';
  }
  if (raw.includes('FISCAL_YEAR_CLOSED')) {
    return 'Năm tài chính đã chốt sổ, không thể mở lại kỳ kế toán này.';
  }
  return raw || 'Không thể khóa sổ kỳ kế toán. Vui lòng thử lại.';
}

export function PeriodClosePage({
  activePeriod,
  isClosed,
  onLockPeriod,
  onNavigate,
}: PeriodClosePageProps) {
  const queryClient = useQueryClient();
  const [reopenReason, setReopenReason] = useState('');

  const healthQuery = useQuery({
    queryKey: ['accounting', 'periods', activePeriod, 'health-check'],
    queryFn: () => setupApi.getPeriodHealthCheck(activePeriod),
    enabled: Boolean(activePeriod),
  });

  const closeMutation = useMutation({
    mutationFn: () => setupApi.closePeriod(activePeriod),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ['accounting', 'periods'] });
      onLockPeriod();
      void message.success(`Đã khóa sổ kỳ ${activePeriod}`);
    },
    onError: (err: Error) => void message.error(formatCloseError(err)),
  });

  const vatNettingMutation = useMutation({
    mutationFn: () => setupApi.postVatNetting(activePeriod),
    onSuccess: async (res) => {
      await queryClient.invalidateQueries({ queryKey: ['accounting', 'periods'] });
      await healthQuery.refetch();
      void message.success(
        res.voucher
          ? `Đã khấu trừ thuế GTGT kỳ ${activePeriod}: ${res.netted_amount} VND`
          : `Kỳ ${activePeriod} không có số dư thuế GTGT cần khấu trừ.`,
      );
    },
    onError: (err: Error) => void message.error(formatCloseError(err)),
  });

  const reopenMutation = useMutation({
    mutationFn: (reason: string) => setupApi.reopenPeriod(activePeriod, reason),
    onSuccess: async () => {
      setReopenReason('');
      await queryClient.invalidateQueries({ queryKey: ['accounting', 'periods'] });
      await healthQuery.refetch();
      void message.success(`Đã mở lại kỳ ${activePeriod}`);
    },
    onError: (err: Error) => void message.error(formatCloseError(err)),
  });

  const closingEntriesMutation = useMutation({
    mutationFn: () => setupApi.postClosingEntries(activePeriod),
    onSuccess: async (res) => {
      await queryClient.invalidateQueries({ queryKey: ['accounting', 'periods'] });
      await healthQuery.refetch();
      void message.success(
        res.voucher
          ? `Đã kết chuyển lãi lỗ kỳ ${activePeriod} (Lãi/lỗ ròng: ${res.net_profit} VND)`
          : `Kỳ ${activePeriod} không có số dư doanh thu/chi phí cần kết chuyển.`,
      );
    },
    onError: (err: Error) => void message.error(formatCloseError(err)),
  });

  const recalcCostMutation = useMutation({
    mutationFn: () => {
      const endDate = data?.end_date ?? `${activePeriod}-28`;
      return tradingApi.recalculateCost(endDate);
    },
    onSuccess: async (res) => {
      await queryClient.invalidateQueries({ queryKey: ['trading', 'reconciliation'] });
      await healthQuery.refetch();
      void message.success(
        `Đã tính giá xuất kho BQGQ kỳ ${res.period_code} (Chênh lệch giá vốn: ${res.total_cogs_delta} VND)`,
      );
    },
    onError: (err: Error) => void message.error(formatCloseError(err)),
  });

  const fiscalYear = activePeriod.slice(0, 4);
  const closeFiscalYearMutation = useMutation({
    mutationFn: () => setupApi.closeFiscalYear(fiscalYear),
    onSuccess: async (res) => {
      await queryClient.invalidateQueries({ queryKey: ['accounting', 'periods'] });
      await healthQuery.refetch();
      void message.success(
        `Đã khóa sổ năm tài chính ${res.year} (Kết chuyển 4212 → 4211: ${res.transferred_4212_to_4211} VND)`,
      );
    },
    onError: (err: Error) => void message.error(formatCloseError(err)),
  });

  const data = healthQuery.data;
  const effectiveClosed = isClosed || Boolean(data?.is_closed);
  const blockingChecks = (data?.checks ?? []).filter((c) => c.status === 'BLOCKED');
  const warningChecks = (data?.checks ?? []).filter((c) => c.status === 'WARNING');
  const otherChecks = (data?.checks ?? []).filter(
    (c) => c.status === 'PASS' || c.status === 'NOT_AVAILABLE',
  );
  const canClose = !effectiveClosed && Boolean(data) && (data?.blocking_count ?? 1) === 0;
  const costingCheck = (data?.checks ?? []).find((c) => c.code === 'PERIODIC_COSTING');
  const closingCheck = (data?.checks ?? []).find((c) => c.code === 'CLOSING_ENTRIES');
  const currentWizardStep = effectiveClosed
    ? 4
    : costingCheck?.status === 'BLOCKED'
      ? 0
      : closingCheck?.status === 'BLOCKED'
        ? 2
        : 3;

  const readinessTag = effectiveClosed ? (
    <Tag color="default">Đã khóa sổ</Tag>
  ) : data?.overall_readiness === 'READY_TO_CLOSE' ? (
    <Tag color="success">Sẵn sàng khóa sổ</Tag>
  ) : data?.overall_readiness === 'BLOCKED' ? (
    <Tag color="error">Bị chặn ({data.blocking_count} lỗi)</Tag>
  ) : null;

  const renderCheckItem = (item: HealthCheckItemDto) => {
    const meta = STATUS_META[item.status];
    return (
      <List.Item
        key={item.code}
        actions={
          item.action_path && onNavigate
            ? [
                <Button
                  key="nav"
                  size="small"
                  type="link"
                  onClick={() => onNavigate(item.action_path as string)}
                >
                  Xem chi tiết
                </Button>,
              ]
            : undefined
        }
      >
        <Space direction="vertical" size={2} style={{ width: '100%' }}>
          <Space wrap>
            {meta.icon}
            <Typography.Text strong>{item.name}</Typography.Text>
            <Tag color={meta.color}>{meta.label}</Tag>
            {item.affected_count > 0 && (
              <Typography.Text type="secondary">
                ({item.affected_count} bản ghi)
              </Typography.Text>
            )}
            {item.amount !== null && (
              <Typography.Text code>{item.amount} VND</Typography.Text>
            )}
          </Space>
          <Typography.Text type="secondary">{item.message}</Typography.Text>
        </Space>
      </List.Item>
    );
  };

  return (
    <Card
      title={
        <Space wrap>
          <Typography.Title level={4} style={{ margin: 0 }}>
            Kiểm tra &amp; Khóa sổ cuối kỳ ({activePeriod})
          </Typography.Title>
          {readinessTag}
        </Space>
      }
      extra={
        <Button
          icon={<ReloadOutlined />}
          onClick={() => void healthQuery.refetch()}
          loading={healthQuery.isFetching}
        >
          Kiểm tra lại
        </Button>
      }
    >
      {effectiveClosed && (
        <Alert
          type="info"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Kỳ ${activePeriod} đã được khóa sổ.`}
          description={
            data?.closed_at
              ? `Thời điểm khóa sổ: ${data.closed_at} (Người thực hiện ID: ${data.closed_by ?? '-'})`
              : undefined
          }
        />
      )}

      {healthQuery.isError && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 16 }}
          message="Không tải được kết quả kiểm tra cuối kỳ"
          description={(healthQuery.error as Error)?.message}
        />
      )}

      {closeMutation.isError && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 16 }}
          message="Khóa sổ thất bại"
          description={formatCloseError(closeMutation.error)}
        />
      )}

      {healthQuery.isLoading ? (
        <div style={{ padding: 24, textAlign: 'center' }}>
          <Spin />
          <Typography.Paragraph type="secondary" style={{ marginTop: 8 }}>
            Đang kiểm tra đối chiếu cuối kỳ...
          </Typography.Paragraph>
        </div>
      ) : (
        data && (
          <>
            {blockingChecks.length > 0 && (
              <Alert
                type="error"
                showIcon
                style={{ marginBottom: 16 }}
                message={`Không thể khóa sổ: còn ${blockingChecks.length} vấn đề bắt buộc cần xử lý`}
                description="Vui lòng khắc phục toàn bộ mục Chặn khóa sổ bên dưới rồi bấm Kiểm tra lại."
              />
            )}

            {blockingChecks.length > 0 && (
              <List
                header={<Typography.Text strong type="danger">Vấn đề chặn khóa sổ ({blockingChecks.length})</Typography.Text>}
                bordered
                dataSource={blockingChecks}
                style={{ marginBottom: 16 }}
                renderItem={renderCheckItem}
              />
            )}

            {warningChecks.length > 0 && (
              <List
                header={<Typography.Text strong>Cảnh báo ({warningChecks.length})</Typography.Text>}
                bordered
                dataSource={warningChecks}
                style={{ marginBottom: 16 }}
                renderItem={renderCheckItem}
              />
            )}

            <List
              header={<Typography.Text strong>Kiểm tra đã đạt &amp; trạng thái khác</Typography.Text>}
              bordered
              dataSource={otherChecks}
              style={{ marginBottom: 16 }}
              renderItem={renderCheckItem}
            />

            <Typography.Paragraph type="secondary" style={{ marginBottom: 16 }}>
              Cập nhật lúc: {data.generated_at} • Chặn: {data.blocking_count} • Cảnh báo: {data.warning_count} • Chưa hỗ trợ: {data.unavailable_count}
            </Typography.Paragraph>
          </>
        )
      )}

      <Card size="small" style={{ marginBottom: 16, background: '#f8fafc' }}>
        <Typography.Text strong style={{ display: 'block', marginBottom: 12 }}>
          Quy trình Khóa sổ Cuối kỳ (4 bước chuẩn TT99/2025)
        </Typography.Text>
        <Steps
          size="small"
          current={currentWizardStep}
          style={{ marginBottom: 16 }}
          items={[
            { title: '1. Tính giá BQGQ' },
            { title: '2. Khấu trừ GTGT (3331→1331)' },
            { title: '3. Kết chuyển Lãi lỗ (911→4212)' },
            { title: '4. Khóa sổ kỳ' },
          ]}
        />
        <Space wrap>
          <Button
            disabled={effectiveClosed}
            loading={recalcCostMutation.isPending}
            onClick={() => recalcCostMutation.mutate()}
          >
            Bước 1: Tính giá xuất kho BQGQ
          </Button>
          <Button
            disabled={effectiveClosed}
            loading={vatNettingMutation.isPending}
            onClick={() => vatNettingMutation.mutate()}
          >
            Bước 2: Khấu trừ thuế GTGT (3331 → 1331)
          </Button>
          <Button
            disabled={effectiveClosed}
            loading={closingEntriesMutation.isPending}
            onClick={() => closingEntriesMutation.mutate()}
          >
            Bước 3: Kết chuyển lãi lỗ (911 → 4212)
          </Button>
          <Popconfirm
            title={`Xác nhận khóa sổ kỳ ${activePeriod}?`}
            description="Sau khi khóa sổ, mọi thao tác ghi sổ, sửa hoặc hủy chứng từ trong kỳ này sẽ bị chặn."
            okText="Khóa sổ"
            cancelText="Hủy"
            disabled={!canClose}
            onConfirm={() => closeMutation.mutate()}
          >
            <Button
              type="primary"
              danger
              icon={<LockOutlined />}
              disabled={!canClose}
              loading={closeMutation.isPending}
            >
              Bước 4: Khóa sổ Kỳ {activePeriod}
            </Button>
          </Popconfirm>
        </Space>
      </Card>

      <Space wrap>
        {effectiveClosed && (
          <Space wrap>
            <Input
              placeholder="Lý do mở lại kỳ..."
              value={reopenReason}
              onChange={(e) => setReopenReason(e.target.value)}
              style={{ width: 220 }}
            />
            <Button
              disabled={!reopenReason.trim()}
              loading={reopenMutation.isPending}
              onClick={() => reopenMutation.mutate(reopenReason)}
            >
              Mở lại kỳ kế toán
            </Button>
          </Space>
        )}
      </Space>

      <Divider />
      <Space wrap align="center">
        <Typography.Text strong>Khóa sổ Năm tài chính {fiscalYear} (4212 → 4211):</Typography.Text>
        <Popconfirm
          title={`Xác nhận khóa sổ năm tài chính ${fiscalYear}?`}
          description="Thao tác này kết chuyển lãi/lỗ chưa phân phối (4212 → 4211) và khóa vĩnh viễn toàn bộ các kỳ trong năm."
          okText="Khóa năm tài chính"
          cancelText="Hủy"
          onConfirm={() => closeFiscalYearMutation.mutate()}
        >
          <Button danger loading={closeFiscalYearMutation.isPending}>
            Khóa sổ Năm tài chính {fiscalYear}
          </Button>
        </Popconfirm>
      </Space>
    </Card>
  );
}
