import { useMemo, useState } from 'react';
import {
  Alert,
  Button,
  Card,
  Col,
  Input,
  Row,
  Space,
  Statistic,
  Table,
  Tabs,
  Tag,
  Typography,
  message,
} from 'antd';
import { useQuery } from '@tanstack/react-query';
import {
  mdmApi,
  reportingApi,
  treasuryApi,
  type PartnerAgingRowDto,
  type PeriodDto,
} from '../../api/client';
import { formatVnd, getErrorMessage } from './format';
import {
  buildOpenInvoiceRows,
  buildPartnerArApRows,
  computeArKpiSummary,
  formatRawDecimalVnd,
  normalizeSupportedCurrency,
  type OpenInvoiceRow,
  type PartnerArApRow,
  type SettlementDraft,
} from './arHelpers';
import { DebtClearingTab } from './DebtClearingTab';
import { PartnerArApDrawer } from './PartnerArApDrawer';

export interface ArApSummaryPageProps {
  periods?: PeriodDto[];
  onCollectPayment?: (draft: SettlementDraft) => void;
}

export function ArApSummaryPage({ periods = [], onCollectPayment }: ArApSummaryPageProps) {
  const [asOf, setAsOf] = useState(() => new Date().toISOString().slice(0, 10));
  const [searchText, setSearchText] = useState('');
  const [drawerState, setDrawerState] = useState<{
    partnerType: 'CUSTOMER' | 'SUPPLIER';
    partner: PartnerArApRow;
  } | null>(null);

  const summaryQuery = useQuery({
    queryKey: ['reporting', 'ar-ap', 'summary'],
    queryFn: reportingApi.arApSummary,
  });
  const arAgingQuery = useQuery({
    queryKey: ['treasury', 'ar-ap', 'aging', 'CUSTOMER', asOf],
    queryFn: () => treasuryApi.arApAging('CUSTOMER', asOf),
  });
  const apAgingQuery = useQuery({
    queryKey: ['treasury', 'ar-ap', 'aging', 'SUPPLIER', asOf],
    queryFn: () => treasuryApi.arApAging('SUPPLIER', asOf),
  });
  const arOpenInvoicesQuery = useQuery({
    queryKey: ['treasury', 'open-invoices', 'CUSTOMER'],
    queryFn: () => treasuryApi.listOpenInvoices('CUSTOMER'),
  });
  const apOpenInvoicesQuery = useQuery({
    queryKey: ['treasury', 'open-invoices', 'SUPPLIER'],
    queryFn: () => treasuryApi.listOpenInvoices('SUPPLIER'),
  });
  const customersQuery = useQuery({
    queryKey: ['mdm', 'customers'],
    queryFn: mdmApi.listCustomers,
  });
  const suppliersQuery = useQuery({
    queryKey: ['mdm', 'suppliers'],
    queryFn: mdmApi.listSuppliers,
  });

  const data = summaryQuery.data;
  const arSummaryList = Array.isArray(data?.ar) ? data.ar : [];
  const apSummaryList = Array.isArray(data?.ap) ? data.ap : [];
  const arAgingList = Array.isArray(arAgingQuery.data?.partners) ? arAgingQuery.data.partners : [];
  const apAgingList = Array.isArray(apAgingQuery.data?.partners) ? apAgingQuery.data.partners : [];
  const rawArOpenInvoices = Array.isArray(arOpenInvoicesQuery.data) ? arOpenInvoicesQuery.data : [];
  const rawApOpenInvoices = Array.isArray(apOpenInvoicesQuery.data) ? apOpenInvoicesQuery.data : [];
  const customers = Array.isArray(customersQuery.data) ? customersQuery.data : [];
  const suppliers = Array.isArray(suppliersQuery.data) ? suppliersQuery.data : [];

  const arKpi = useMemo(() => computeArKpiSummary(arAgingList), [arAgingList]);
  const apKpi = useMemo(() => computeArKpiSummary(apAgingList), [apAgingList]);

  const customerRows = useMemo(
    () => buildPartnerArApRows(arSummaryList, arAgingList, customers, 'KH'),
    [arSummaryList, arAgingList, customers],
  );
  const supplierRows = useMemo(
    () => buildPartnerArApRows(apSummaryList, apAgingList, suppliers, 'NCC'),
    [apSummaryList, apAgingList, suppliers],
  );

  const arOpenInvoiceRows = useMemo(
    () => buildOpenInvoiceRows(rawArOpenInvoices, customers, 'KH'),
    [rawArOpenInvoices, customers],
  );
  const apOpenInvoiceRows = useMemo(
    () => buildOpenInvoiceRows(rawApOpenInvoices, suppliers, 'NCC'),
    [rawApOpenInvoices, suppliers],
  );

  const needle = searchText.trim().toLowerCase();
  const filterPartners = (rows: PartnerArApRow[]) =>
    !needle
      ? rows
      : rows.filter(
          (r) =>
            r.code.toLowerCase().includes(needle) ||
            r.name.toLowerCase().includes(needle) ||
            (r.taxCode ?? '').toLowerCase().includes(needle),
        );

  const filterInvoices = (rows: OpenInvoiceRow[]) =>
    !needle
      ? rows
      : rows.filter(
          (r) =>
            r.voucherNumber.toLowerCase().includes(needle) ||
            r.partnerCode.toLowerCase().includes(needle) ||
            r.partnerName.toLowerCase().includes(needle),
        );

  const filteredCustomerRows = useMemo(() => filterPartners(customerRows), [customerRows, needle]);
  const filteredSupplierRows = useMemo(() => filterPartners(supplierRows), [supplierRows, needle]);
  const filteredArOpenInvoices = useMemo(
    () => filterInvoices(arOpenInvoiceRows),
    [arOpenInvoiceRows, needle],
  );
  const filteredApOpenInvoices = useMemo(
    () => filterInvoices(apOpenInvoiceRows),
    [apOpenInvoiceRows, needle],
  );

  const arAgingByPartnerId = useMemo(
    () => new Map(arAgingList.map((row) => [row.partner_id, row])),
    [arAgingList],
  );
  const apAgingByPartnerId = useMemo(
    () => new Map(apAgingList.map((row) => [row.partner_id, row])),
    [apAgingList],
  );

  const partnerColumns = (partnerType: 'CUSTOMER' | 'SUPPLIER') => {
    const isCustomer = partnerType === 'CUSTOMER';
    const mode = isCustomer ? 'AR_RECEIPT' : 'AP_PAYMENT';
    const actionText = isCustomer ? 'Thu tiền' : 'Trả tiền';
    return [
      { title: isCustomer ? 'Mã KH' : 'Mã NCC', dataIndex: 'code', width: 110 },
      { title: isCustomer ? 'Tên khách hàng' : 'Tên nhà cung cấp', dataIndex: 'name' },
      {
        title: 'MST',
        dataIndex: 'taxCode',
        width: 130,
        render: (v: string | null) => v ?? '—',
      },
      {
        title: 'Trong hạn (0–30d)',
        dataIndex: 'bucket0To30',
        align: 'right' as const,
        width: 150,
        render: (v: string) => formatRawDecimalVnd(v),
      },
      {
        title: 'Quá hạn (>30d)',
        dataIndex: 'overdueOver30',
        align: 'right' as const,
        width: 150,
        render: (v: string) =>
          v !== '0' ? <Tag color="red">{formatRawDecimalVnd(v)}</Tag> : formatRawDecimalVnd(v),
      },
      {
        title: 'Dư cuối kỳ (VND)',
        dataIndex: 'netBalance',
        align: 'right' as const,
        width: 160,
        render: (v: string) => formatVnd(v),
      },
      {
        title: 'Hành động',
        key: 'actions',
        width: 170,
        render: (_: unknown, row: PartnerArApRow) => (
          <Space size={4}>
            <Button
              size="small"
              onClick={(e) => {
                e.stopPropagation();
                setDrawerState({ partnerType, partner: row });
              }}
            >
              Chi tiết
            </Button>
            {onCollectPayment && (
              <Button
                size="small"
                type="primary"
                onClick={(e) => {
                  e.stopPropagation();
                  onCollectPayment({ mode, partnerId: row.partnerId });
                }}
              >
                {actionText}
              </Button>
            )}
          </Space>
        ),
      },
    ];
  };

  const openInvoiceColumns = (partnerType: 'CUSTOMER' | 'SUPPLIER') => {
    const isCustomer = partnerType === 'CUSTOMER';
    const mode = isCustomer ? 'AR_RECEIPT' : 'AP_PAYMENT';
    const actionText = isCustomer ? 'Thu tiền' : 'Trả tiền';
    return [
      { title: 'Số CT', dataIndex: 'voucherNumber', width: 130 },
      { title: 'Ngày CT', dataIndex: 'postingDate', width: 115 },
      { title: isCustomer ? 'Mã KH' : 'Mã NCC', dataIndex: 'partnerCode', width: 100 },
      { title: isCustomer ? 'Khách hàng' : 'Nhà cung cấp', dataIndex: 'partnerName' },
      { title: 'Tiền tệ', dataIndex: 'currencyCode', width: 80 },
      {
        title: 'Giá trị gốc',
        dataIndex: 'originalAmount',
        align: 'right' as const,
        render: (v: string) => formatVnd(v),
      },
      {
        title: isCustomer ? 'Đã thu' : 'Đã trả',
        dataIndex: 'allocatedAmount',
        align: 'right' as const,
        render: (v: string) => formatVnd(v),
      },
      {
        title: isCustomer ? 'Còn phải thu' : 'Còn phải trả',
        dataIndex: 'openAmount',
        align: 'right' as const,
        render: (v: string, row: OpenInvoiceRow) =>
          row.currencyCode === 'VND'
            ? `${formatVnd(v)} đ`
            : `${row.openForeignAmount ?? v} ${row.currencyCode}`,
      },
      {
        title: '',
        key: 'collect',
        width: 100,
        render: (_: unknown, row: OpenInvoiceRow) =>
          onCollectPayment ? (
            <Button
              size="small"
              type="primary"
              onClick={() => {
                const cur = normalizeSupportedCurrency(row.currencyCode);
                onCollectPayment({
                  mode,
                  partnerId: row.partnerId,
                  invoiceId: row.voucherId,
                  currencyCode: cur,
                  amount:
                    cur === 'VND'
                      ? row.openAmount
                      : (row.openForeignAmount ?? row.openAmount),
                });
              }}
            >
              {actionText}
            </Button>
          ) : null,
      },
    ];
  };

  return (
    <>
      <Card
        title={
          <Typography.Title level={4} style={{ margin: 0 }}>
            Tổng hợp Công nợ Phải thu / Phải trả
          </Typography.Title>
        }
        styles={{
          header: { flexWrap: 'wrap', gap: 8, paddingTop: 12, paddingBottom: 12 },
          title: { flex: '1 1 auto', overflow: 'visible', whiteSpace: 'normal' },
        }}
        extra={
          <Space wrap>
            <Space size={6}>
              <Typography.Text>Ngày chốt:</Typography.Text>
              <Input
                type="date"
                aria-label="Ngày chốt"
                value={asOf}
                onChange={(e) => setAsOf(e.target.value)}
                style={{ width: 150 }}
              />
            </Space>
            <Input.Search
              allowClear
              placeholder="Tìm mã, tên đối tượng, MST..."
              value={searchText}
              onChange={(e) => setSearchText(e.target.value)}
              style={{ width: 220 }}
            />
            <Button
              onClick={() => {
                void reportingApi
                  .downloadExcel('ar-ap', { as_of: asOf })
                  .then(() => message.success('Đã xuất Công nợ 131/331 (.xlsx)'))
                  .catch((err) => message.error(getErrorMessage(err)));
              }}
            >
              Xuất Excel
            </Button>
          </Space>
        }
      >
        {summaryQuery.isError && (
          <Alert
            type="error"
            showIcon
            style={{ marginBottom: 16 }}
            message={`Không tải được báo cáo công nợ: ${getErrorMessage(summaryQuery.error)}`}
          />
        )}
        {(arAgingQuery.isError || apAgingQuery.isError || customersQuery.isError || suppliersQuery.isError) && (
          <Alert
            type="error"
            showIcon
            style={{ marginBottom: 16 }}
            message={`Không tải được dữ liệu tuổi nợ/đối tượng: ${getErrorMessage(arAgingQuery.error ?? apAgingQuery.error ?? customersQuery.error ?? suppliersQuery.error)}`}
          />
        )}

        <Row gutter={[16, 16]} style={{ marginBottom: 16 }}>
          <Col xs={24} sm={12} lg={6}>
            <Card size="small">
              <Statistic
                title="Tổng phải thu (131)"
                value={formatRawDecimalVnd(arKpi.totalReceivable)}
                suffix="đ"
                formatter={(v) => String(v)}
              />
            </Card>
          </Col>
          <Col xs={24} sm={12} lg={6}>
            <Card size="small">
              <Statistic
                title="Trong hạn (0–30 ngày)"
                value={formatRawDecimalVnd(arKpi.current0To30)}
                suffix="đ"
                valueStyle={{ color: '#1677ff' }}
                formatter={(v) => String(v)}
              />
            </Card>
          </Col>
          <Col xs={24} sm={12} lg={6}>
            <Card size="small">
              <Statistic
                title="Quá hạn (> 30 ngày)"
                value={formatRawDecimalVnd(arKpi.overdueOver30)}
                suffix="đ"
                valueStyle={{ color: arKpi.overdueOver30 !== '0' ? '#cf1322' : undefined }}
                formatter={(v) => String(v)}
              />
            </Card>
          </Col>
          <Col xs={24} sm={12} lg={6}>
            <Card size="small">
              <Statistic
                title="Tiền ứng trước (chưa cấn trừ)"
                value={formatRawDecimalVnd(arKpi.unappliedCredits)}
                suffix="đ"
                formatter={(v) => String(v)}
              />
            </Card>
          </Col>
        </Row>

        {data && (
          <Space direction="vertical" style={{ width: '100%', marginBottom: 16 }}>
            <Alert
              type={data.ar_reconciled ? 'success' : 'warning'}
              showIcon
              message={`Đối chiếu TK 131: Sổ chi tiết ${formatVnd(data.ar_subledger_total)} đ / Sổ cái ${formatVnd(data.ar_gl_balance)} đ — ${data.ar_reconciled ? 'Khớp' : 'Lệch'}`}
            />
            <Alert
              type={data.ap_reconciled ? 'success' : 'warning'}
              showIcon
              message={`Đối chiếu TK 331: Sổ chi tiết ${formatVnd(data.ap_subledger_total)} đ / Sổ cái ${formatVnd(data.ap_gl_balance)} đ — ${data.ap_reconciled ? 'Khớp' : 'Lệch'}`}
            />
          </Space>
        )}

        <Tabs
          items={[
            {
              key: 'ar',
              label: 'Phải thu khách hàng (131)',
              children: (
                <Table<PartnerArApRow>
                  rowKey="_rowKey"
                  loading={summaryQuery.isLoading || arAgingQuery.isLoading}
                  pagination={false}
                  dataSource={filteredCustomerRows}
                  locale={{ emptyText: 'Chưa có công nợ phải thu.' }}
                  onRow={(record) => ({
                    onClick: () => setDrawerState({ partnerType: 'CUSTOMER', partner: record }),
                    style: { cursor: 'pointer' },
                  })}
                  columns={partnerColumns('CUSTOMER')}
                />
              ),
            },
            {
              key: 'open-invoices',
              label: `Hóa đơn chưa thu (${filteredArOpenInvoices.length})`,
              children: (
                <>
                  {arOpenInvoicesQuery.isError && (
                    <Alert
                      type="error"
                      showIcon
                      style={{ marginBottom: 12 }}
                      message={`Không tải được danh sách hóa đơn chưa thu: ${getErrorMessage(arOpenInvoicesQuery.error)}`}
                    />
                  )}
                  <Table<OpenInvoiceRow>
                    rowKey="_rowKey"
                    loading={arOpenInvoicesQuery.isLoading}
                    pagination={false}
                    dataSource={filteredArOpenInvoices}
                    locale={{ emptyText: 'Không có hóa đơn chưa thu.' }}
                    columns={openInvoiceColumns('CUSTOMER')}
                  />
                </>
              ),
            },
            {
              key: 'ap',
              label: 'Phải trả người bán (331)',
              children: (
                <Space direction="vertical" size={16} style={{ width: '100%' }}>
                  <Row gutter={[16, 16]}>
                    <Col xs={24} sm={12} lg={6}>
                      <Card size="small">
                        <Statistic
                          title="Tổng phải trả (331)"
                          value={formatRawDecimalVnd(apKpi.totalReceivable)}
                          suffix="đ"
                          formatter={(v) => String(v)}
                        />
                      </Card>
                    </Col>
                    <Col xs={24} sm={12} lg={6}>
                      <Card size="small">
                        <Statistic
                          title="Trong hạn (0–30 ngày)"
                          value={formatRawDecimalVnd(apKpi.current0To30)}
                          suffix="đ"
                          valueStyle={{ color: '#1677ff' }}
                          formatter={(v) => String(v)}
                        />
                      </Card>
                    </Col>
                    <Col xs={24} sm={12} lg={6}>
                      <Card size="small">
                        <Statistic
                          title="Quá hạn (> 30 ngày)"
                          value={formatRawDecimalVnd(apKpi.overdueOver30)}
                          suffix="đ"
                          valueStyle={{ color: apKpi.overdueOver30 !== '0' ? '#cf1322' : undefined }}
                          formatter={(v) => String(v)}
                        />
                      </Card>
                    </Col>
                    <Col xs={24} sm={12} lg={6}>
                      <Card size="small">
                        <Statistic
                          title="Trả trước NCC (chưa cấn trừ)"
                          value={formatRawDecimalVnd(apKpi.unappliedCredits)}
                          suffix="đ"
                          formatter={(v) => String(v)}
                        />
                      </Card>
                    </Col>
                  </Row>
                  <Table<PartnerArApRow>
                    rowKey="_rowKey"
                    loading={summaryQuery.isLoading || apAgingQuery.isLoading}
                    pagination={false}
                    dataSource={filteredSupplierRows}
                    locale={{ emptyText: 'Chưa có công nợ phải trả.' }}
                    onRow={(record) => ({
                      onClick: () => setDrawerState({ partnerType: 'SUPPLIER', partner: record }),
                      style: { cursor: 'pointer' },
                    })}
                    columns={partnerColumns('SUPPLIER')}
                  />
                </Space>
              ),
            },
            {
              key: 'ap-open-invoices',
              label: `Hóa đơn mua chưa trả (${filteredApOpenInvoices.length})`,
              children: (
                <>
                  {apOpenInvoicesQuery.isError && (
                    <Alert
                      type="error"
                      showIcon
                      style={{ marginBottom: 12 }}
                      message={`Không tải được danh sách hóa đơn mua chưa trả: ${getErrorMessage(apOpenInvoicesQuery.error)}`}
                    />
                  )}
                  <Table<OpenInvoiceRow>
                    rowKey="_rowKey"
                    loading={apOpenInvoicesQuery.isLoading}
                    pagination={false}
                    dataSource={filteredApOpenInvoices}
                    locale={{ emptyText: 'Không có hóa đơn mua chưa trả.' }}
                    columns={openInvoiceColumns('SUPPLIER')}
                  />
                </>
              ),
            },
            {
              key: 'clearing',
              label: 'Cấn trừ công nợ (131 / 331)',
              children: <DebtClearingTab periods={periods} />,
            },
            {
              key: 'aging',
              label: 'Tuổi nợ (Aging)',
              children: (
                <Space direction="vertical" style={{ width: '100%' }}>
                  <Typography.Title level={5}>Tuổi nợ Phải thu (131)</Typography.Title>
                  <Table<PartnerAgingRowDto>
                    rowKey="partner_id"
                    loading={arAgingQuery.isLoading}
                    pagination={false}
                    dataSource={arAgingList}
                    locale={{ emptyText: 'Chưa có dữ liệu tuổi nợ phải thu.' }}
                    columns={[
                      { title: 'ID KH', dataIndex: 'partner_id', width: 90 },
                      {
                        title: '0–30 ngày',
                        dataIndex: 'bucket_0_30',
                        align: 'right',
                        render: (v: string) => formatVnd(v),
                      },
                      {
                        title: '31–60 ngày',
                        dataIndex: 'bucket_31_60',
                        align: 'right',
                        render: (v: string) => formatVnd(v),
                      },
                      {
                        title: '61–90 ngày',
                        dataIndex: 'bucket_61_90',
                        align: 'right',
                        render: (v: string) => formatVnd(v),
                      },
                      {
                        title: '> 90 ngày',
                        dataIndex: 'bucket_over_90',
                        align: 'right',
                        render: (v: string) => formatVnd(v),
                      },
                      {
                        title: 'Chưa cấn trừ',
                        dataIndex: 'unapplied_credits',
                        align: 'right',
                        render: (v: string) => formatVnd(v),
                      },
                      {
                        title: 'Tổng nợ (đ)',
                        dataIndex: 'net_balance',
                        align: 'right',
                        render: (v: string) => formatVnd(v),
                      },
                    ]}
                  />
                  <Typography.Title level={5}>Tuổi nợ Phải trả (331)</Typography.Title>
                  <Table<PartnerAgingRowDto>
                    rowKey="partner_id"
                    loading={apAgingQuery.isLoading}
                    pagination={false}
                    dataSource={apAgingList}
                    locale={{ emptyText: 'Chưa có dữ liệu tuổi nợ phải trả.' }}
                    columns={[
                      { title: 'ID NCC', dataIndex: 'partner_id', width: 90 },
                      {
                        title: '0–30 ngày',
                        dataIndex: 'bucket_0_30',
                        align: 'right',
                        render: (v: string) => formatVnd(v),
                      },
                      {
                        title: '31–60 ngày',
                        dataIndex: 'bucket_31_60',
                        align: 'right',
                        render: (v: string) => formatVnd(v),
                      },
                      {
                        title: '61–90 ngày',
                        dataIndex: 'bucket_61_90',
                        align: 'right',
                        render: (v: string) => formatVnd(v),
                      },
                      {
                        title: '> 90 ngày',
                        dataIndex: 'bucket_over_90',
                        align: 'right',
                        render: (v: string) => formatVnd(v),
                      },
                      {
                        title: 'Chưa cấn trừ',
                        dataIndex: 'unapplied_credits',
                        align: 'right',
                        render: (v: string) => formatVnd(v),
                      },
                      {
                        title: 'Tổng nợ (đ)',
                        dataIndex: 'net_balance',
                        align: 'right',
                        render: (v: string) => formatVnd(v),
                      },
                    ]}
                  />
                </Space>
              ),
            },
          ]}
        />
      </Card>

      <PartnerArApDrawer
        open={drawerState !== null}
        partnerType={drawerState?.partnerType ?? 'CUSTOMER'}
        partner={drawerState?.partner ?? null}
        agingRow={
          drawerState
            ? ((drawerState.partnerType === 'CUSTOMER'
                ? arAgingByPartnerId.get(drawerState.partner.partnerId)
                : apAgingByPartnerId.get(drawerState.partner.partnerId)) ?? null)
            : null
        }
        asOf={asOf}
        onClose={() => setDrawerState(null)}
        onSettlePayment={onCollectPayment}
      />
    </>
  );
}
