import { useMemo, useState } from 'react';
import {
  Alert,
  Button,
  Card,
  Col,
  Descriptions,
  Divider,
  Empty,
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
import { glApi } from '../../api/client';
import { StatusBadge, type StatusKind } from '../../components/StatusBadge';
import { formatScaledDecimal, parseDecimalScaled } from './VoucherFormPage';

export interface VoucherSummary {
  id: number;
  voucherNumber: string;
  postingDate: string;
  periodCode: string;
  description: string;
  status: Extract<StatusKind, 'POSTED' | 'REVERSED' | 'VOIDED'>;
}

interface VoucherMasterRow extends VoucherSummary {
  _rowKey: string;
}

export interface VoucherListPageProps {
  onCreateNew: () => void;
  onViewDetail: (voucher: VoucherSummary) => void;
}

function fmtMoneyStr(raw: string | undefined | null): string {
  const scaled = parseDecimalScaled(raw ?? '0');
  return scaled === null ? (raw ?? '0') : formatScaledDecimal(scaled);
}

export function VoucherListPage({
  onCreateNew,
  onViewDetail,
}: VoucherListPageProps) {
  const [page, setPage] = useState(1);
  const pageSize = 50;
  const [search, setSearch] = useState('');
  const [fromDate, setFromDate] = useState('');
  const [toDate, setToDate] = useState('');
  const [statusFilter, setStatusFilter] = useState<string>('ALL');
  const [selectedVoucherId, setSelectedVoucherId] = useState<number | null>(null);

  const { data: voucherPage, isLoading, isError, error } = useQuery({
    queryKey: ['gl', 'vouchers', page, pageSize],
    queryFn: () => glApi.listVouchersPage(pageSize, (page - 1) * pageSize),
    retry: false,
  });

  const source: VoucherMasterRow[] = useMemo(
    () =>
      voucherPage?.items
        ? voucherPage.items.map((v) => ({
            _rowKey: String(v.id),
            id: v.id,
            voucherNumber: v.voucher_number,
            postingDate: v.posting_date,
            periodCode: v.period_code,
            description: v.description,
            status: v.status,
          }))
        : [],
    [voucherPage?.items],
  );

  const filtered = useMemo(
    () =>
      source.filter((v) => {
        const q = search.trim().toLowerCase();
        const matchSearch =
          !q ||
          v.voucherNumber.toLowerCase().includes(q) ||
          v.description.toLowerCase().includes(q);
        const matchStatus = statusFilter === 'ALL' || v.status === statusFilter;
        const matchFrom = !fromDate || v.postingDate >= fromDate;
        const matchTo = !toDate || v.postingDate <= toDate;
        return matchSearch && matchStatus && matchFrom && matchTo;
      }),
    [source, search, statusFilter, fromDate, toDate],
  );

  const activeVoucherId =
    selectedVoucherId && filtered.some((v) => v.id === selectedVoucherId)
      ? selectedVoucherId
      : (filtered[0]?.id ?? null);

  const detailQuery = useQuery({
    queryKey: ['gl', 'voucher-detail', activeVoucherId],
    queryFn: () => glApi.getVoucher(activeVoucherId!),
    enabled: activeVoucherId !== null,
    retry: false,
  });

  const postedCount = filtered.filter((v) => v.status === 'POSTED').length;
  const reversedOrVoidedCount = filtered.length - postedCount;

  const detailLines = (detailQuery.data?.lines ?? []).map((l) => ({
    ...l,
    _rowKey: `${detailQuery.data?.id ?? 0}-${l.line_no}`,
  }));

  return (
    <Card
      styles={{
        header: { flexWrap: 'wrap', gap: 8 },
        title: { flex: '1 1 auto', overflow: 'visible', whiteSpace: 'normal' },
      }}
      title={
        <Space wrap>
          <Typography.Title level={4} style={{ margin: 0 }}>
            Danh sách Chứng từ
          </Typography.Title>
          <Tag color="geekblue">Master-Detail</Tag>
        </Space>
      }
      extra={
        <Button type="primary" icon={<PlusOutlined />} onClick={onCreateNew}>
          Lập Chứng từ
        </Button>
      }
    >
      {/* KPI Summary Strip */}
      <Row gutter={[16, 12]} style={{ marginBottom: 16 }}>
        <Col xs={12} sm={6}>
          <Statistic
            title="Tổng chứng từ (hiển thị)"
            value={filtered.length}
            formatter={(v) => String(v)}
          />
        </Col>
        <Col xs={12} sm={6}>
          <Statistic
            title="Tổng toàn sổ"
            value={voucherPage?.total ?? filtered.length}
            formatter={(v) => String(v)}
          />
        </Col>
        <Col xs={12} sm={6}>
          <Statistic
            title="Đã ghi sổ"
            value={postedCount}
            valueStyle={{ color: '#16a34a' }}
            formatter={(v) => String(v)}
          />
        </Col>
        <Col xs={12} sm={6}>
          <Statistic
            title="Đã đảo / Hủy"
            value={reversedOrVoidedCount}
            valueStyle={{ color: reversedOrVoidedCount > 0 ? '#dc2626' : undefined }}
            formatter={(v) => String(v)}
          />
        </Col>
      </Row>

      {/* Filter Strip */}
      <Space wrap style={{ marginBottom: 16 }}>
        <Input.Search
          placeholder="Tìm số chứng từ hoặc diễn giải..."
          allowClear
          value={search}
          onChange={(e) => {
            setSearch(e.target.value);
            setPage(1);
          }}
          style={{ width: 260 }}
        />
        <Input
          type="date"
          value={fromDate}
          onChange={(e) => {
            setFromDate(e.target.value);
            setPage(1);
          }}
          style={{ width: 145 }}
          aria-label="Từ ngày"
        />
        <Input
          type="date"
          value={toDate}
          onChange={(e) => {
            setToDate(e.target.value);
            setPage(1);
          }}
          style={{ width: 145 }}
          aria-label="Đến ngày"
        />
        <Select
          value={statusFilter}
          onChange={(val) => {
            setStatusFilter(val);
            setPage(1);
          }}
          style={{ width: 170 }}
          options={[
            { value: 'ALL', label: 'Tất cả trạng thái' },
            { value: 'POSTED', label: 'Đã ghi sổ' },
            { value: 'REVERSED', label: 'Đã đảo' },
            { value: 'VOIDED', label: 'Đã hủy (Void)' },
          ]}
        />
      </Space>

      {isError && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Không tải được danh sách chứng từ: ${(error as Error).message}`}
        />
      )}

      {/* Master Grid */}
      <Table<VoucherMasterRow>
        rowKey="_rowKey"
        size="small"
        loading={isLoading}
        dataSource={filtered}
        scroll={{ x: 760 }}
        onRow={(record) => ({
          onClick: () => setSelectedVoucherId(record.id),
          style: {
            cursor: 'pointer',
            background: record.id === activeVoucherId ? '#eef2ff' : undefined,
          },
        })}
        pagination={{
          current: page,
          pageSize,
          total:
            search.trim() || statusFilter !== 'ALL' || fromDate || toDate
              ? filtered.length
              : (voucherPage?.total ?? filtered.length),
          onChange: (nextPage) => setPage(nextPage),
          showSizeChanger: false,
        }}
        columns={[
          { title: 'Ngày HT', dataIndex: 'postingDate', key: 'postingDate', width: 110 },
          { title: 'Kỳ', dataIndex: 'periodCode', key: 'periodCode', width: 85 },
          {
            title: 'Số CT',
            dataIndex: 'voucherNumber',
            key: 'voucherNumber',
            width: 155,
            render: (num: string, r) => (
              <Typography.Text strong={r.id === activeVoucherId}>{num}</Typography.Text>
            ),
          },
          { title: 'Diễn giải', dataIndex: 'description', key: 'description' },
          {
            title: 'Trạng thái',
            dataIndex: 'status',
            key: 'status',
            width: 120,
            render: (s: VoucherSummary['status']) => <StatusBadge status={s} />,
          },
          {
            title: 'Hành động',
            key: 'action',
            width: 120,
            render: (_, r) => (
              <Button
                size="small"
                type="link"
                onClick={(e) => {
                  e.stopPropagation();
                  onViewDetail(r);
                }}
              >
                Xem chi tiết
              </Button>
            ),
          },
        ]}
      />

      <Divider style={{ margin: '16px 0' }} />

      {/* Bottom 3-Tab Detail Panel */}
      <Typography.Title level={5} style={{ marginTop: 0, marginBottom: 8 }}>
        Chi tiết chứng từ{detailQuery.data ? `: ${detailQuery.data.voucher_number}` : ''}
      </Typography.Title>

      {detailQuery.isError && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 12 }}
          message={`Không tải được chi tiết chứng từ: ${(detailQuery.error as Error).message}`}
        />
      )}

      {activeVoucherId === null ? (
        <Empty description="Chọn một chứng từ ở bảng trên để xem hạch toán" />
      ) : (
        <Tabs
          defaultActiveKey="lines"
          items={[
            {
              key: 'lines',
              label: `1. Hạch toán Nợ / Có (${detailLines.length})`,
              children: (
                <Table
                  rowKey="_rowKey"
                  size="small"
                  loading={detailQuery.isLoading}
                  dataSource={detailLines}
                  pagination={false}
                  columns={[
                    { title: 'Dòng', dataIndex: 'line_no', width: 65, align: 'center' },
                    { title: 'Số TK', dataIndex: 'account_code', width: 110 },
                    { title: 'Tên tài khoản', dataIndex: 'account_name' },
                    {
                      title: 'Phát sinh Nợ',
                      dataIndex: 'debit',
                      align: 'right',
                      width: 150,
                      render: (v: string) => `${fmtMoneyStr(v)} đ`,
                    },
                    {
                      title: 'Phát sinh Có',
                      dataIndex: 'credit',
                      align: 'right',
                      width: 150,
                      render: (v: string) => `${fmtMoneyStr(v)} đ`,
                    },
                  ]}
                />
              ),
            },
            {
              key: 'vat',
              label: `2. Hóa đơn GTGT${detailQuery.data?.invoice_no ? ` (${detailQuery.data.invoice_no})` : ''}`,
              children: (
                <Descriptions bordered size="small" column={{ xs: 1, sm: 2 }}>
                  <Descriptions.Item label="Ký hiệu hóa đơn">
                    {detailQuery.data?.invoice_serial || '—'}
                  </Descriptions.Item>
                  <Descriptions.Item label="Số hóa đơn">
                    {detailQuery.data?.invoice_no || '—'}
                  </Descriptions.Item>
                  <Descriptions.Item label="Ngày hóa đơn">
                    {detailQuery.data?.invoice_date || '—'}
                  </Descriptions.Item>
                  <Descriptions.Item label="MST đối tác">
                    {detailQuery.data?.partner_tax_code || '—'}
                  </Descriptions.Item>
                </Descriptions>
              ),
            },
            {
              key: 'meta',
              label: '3. Thông tin khác / Đảo',
              children: (
                <Descriptions bordered size="small" column={{ xs: 1, sm: 2 }}>
                  <Descriptions.Item label="Tổng tiền">
                    {detailQuery.data ? `${fmtMoneyStr(detailQuery.data.total_amount)} đ` : '—'}
                  </Descriptions.Item>
                  <Descriptions.Item label="Loại điều chỉnh">
                    {detailQuery.data?.correction_type || 'Chứng từ gốc'}
                  </Descriptions.Item>
                  <Descriptions.Item label="Đảo của chứng từ ID">
                    {detailQuery.data?.reversal_of_voucher_id ?? '—'}
                  </Descriptions.Item>
                  <Descriptions.Item label="Trạng thái">
                    {detailQuery.data?.status ? (
                      <StatusBadge status={detailQuery.data.status as VoucherSummary['status']} />
                    ) : (
                      '—'
                    )}
                  </Descriptions.Item>
                </Descriptions>
              ),
            },
          ]}
        />
      )}
    </Card>
  );
}
